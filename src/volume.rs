use flate2::read::GzDecoder;
use nalgebra::Vector3;
use nifti::{IntoNdArray, NiftiHeader, NiftiObject, ReaderOptions};
use std::{error::Error, io::Read, path::Path};

pub const SIZE: [usize; 3] = [197, 233, 189];
pub const CENTER: [i32; 3] = [98, 118, 80];
const COUNT: usize = 197 * 233 * 189;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct Volume {
    pub surface: Vec<u8>,
    data: Vec<u8>,
    pub label: &'static str,
}

fn index(x: usize, y: usize, z: usize) -> usize {
    (x * SIZE[1] + y) * SIZE[2] + z
}

impl Volume {
    pub fn demo() -> Result<Self> {
        let mut data = Vec::new();
        GzDecoder::new(&include_bytes!("../atlas.gz")[..]).read_to_end(&mut data)?;
        if data.len() != COUNT || !include_bytes!("../brain.bin").len().is_multiple_of(7) {
            return Err("Invalid atlas size".into());
        }
        Ok(Self {
            surface: include_bytes!("../brain.bin").to_vec(),
            data,
            label: "ICBM 152",
        })
    }

    pub fn load(path: &Path, threshold: u8) -> Result<Self> {
        let header = NiftiHeader::from_file(path)?;
        if header.dim[0] != 3 || header.dim[1..4].iter().any(|&size| size < 2) {
            return Err(
                "Expected a 3D NIfTI-1 volume; extract one frame before loading a time series"
                    .into(),
            );
        }
        let count = header.dim[1..4]
            .iter()
            .map(|&size| u64::from(size))
            .product::<u64>();
        if count > 64 * 1024 * 1024 {
            return Err("Volume exceeds 64 million voxels; downsample first".into());
        }
        if !matches!(header.datatype, 2 | 4 | 8 | 16 | 64 | 256 | 512 | 768) {
            return Err("Expected scalar MRI intensities".into());
        }
        if header.magic != *b"n+1\0"
            || !header.vox_offset.is_finite()
            || !(352.0..=16777216.0).contains(&header.vox_offset)
        {
            return Err(
                "Expected a single-file NIfTI-1 image with at most 16 MiB of header data".into(),
            );
        }
        if header.sform_code == 0 && header.qform_code == 0 {
            return Err("No spatial transform: supply an sform or qform".into());
        }
        if header.sform_code == 0
            && (header.pixdim[1..4].iter().any(|&size| size <= 0.)
                || header.pixdim[0].abs() != 1.
                || header.quatern_b.powi(2) + header.quatern_c.powi(2) + header.quatern_d.powi(2)
                    > 1.0000001)
        {
            return Err("Invalid qform".into());
        }
        let transform = header.affine::<f32>().fixed_view::<3, 3>(0, 0).into_owned();
        if !transform.iter().all(|value| value.is_finite()) {
            return Err("Invalid spatial transform".into());
        }
        let inverse = transform
            .try_inverse()
            .ok_or("Singular spatial transform")?;
        let image = ReaderOptions::new()
            .read_file(path)?
            .into_volume()
            .into_ndarray::<f32>()?;
        let peak = image
            .iter()
            .filter(|value| value.is_finite())
            .copied()
            .fold(0f32, f32::max);
        if peak <= 0. {
            return Err("No positive signal".into());
        }
        let shape = image.shape();
        let origin = Vector3::from_fn(|axis, _| (shape[axis] - 1) as f32 * 0.5);
        let span = transform.abs() * origin;
        let step = span.max() / 76.;
        if !step.is_finite() || step <= 0. {
            return Err("Invalid image spacing".into());
        }
        let mut data = vec![0; COUNT];
        for x in 21..=175 {
            for y in 41..=195 {
                for z in 3..=157 {
                    let source = origin
                        + inverse
                            * Vector3::new(x as f32 - 98., y as f32 - 118., z as f32 - 80.)
                            * step;
                    let voxel = source.map(|v| v.round() as isize);
                    if (0..3).all(|axis| (0..shape[axis] as isize).contains(&voxel[axis])) {
                        let value = image[[voxel.x as usize, voxel.y as usize, voxel.z as usize]];
                        if value.is_finite() {
                            data[index(x, y, z)] = (255. * (value / peak)) as u8;
                        }
                    }
                }
            }
        }
        let mut surface = Vec::new();
        let strides = [SIZE[1] * SIZE[2], SIZE[2], 1];
        for x in 21..=175 {
            for y in 41..=195 {
                for z in 3..=157 {
                    let at = index(x, y, z);
                    if data[at] < threshold
                        || strides.iter().all(|&stride| {
                            data[at - stride] >= threshold && data[at + stride] >= threshold
                        })
                    {
                        continue;
                    }
                    let normal = Vector3::from_fn(|axis, _| {
                        let delta = 2 * strides[axis];
                        data[at - delta] as f32 - data[at + delta] as f32
                    })
                    .try_normalize(0.01)
                    .unwrap_or_default();
                    surface.extend([x as u8, y as u8, z as u8]);
                    surface.extend(normal.iter().map(|v| (128. + 126. * v) as u8));
                    surface.push(140);
                }
            }
        }
        if surface.is_empty() {
            return Err("No visible surface; lower --threshold".into());
        }
        Ok(Self {
            surface,
            data,
            label: "NIfTI",
        })
    }

    pub fn slice(&self, axis: usize, offset: i32) -> Vec<[u8; 4]> {
        let mut points = Vec::new();
        let mut pos = [0; 3];
        let first = (axis + 1) % 3;
        let second = (axis + 2) % 3;
        pos[axis] = (CENTER[axis] + offset) as usize;
        for row in 0..SIZE[first] {
            pos[first] = row;
            for col in 0..SIZE[second] {
                pos[second] = col;
                let value = self.data[index(pos[0], pos[1], pos[2])];
                if value > 0 {
                    points.push([pos[0] as u8, pos[1] as u8, pos[2] as u8, value]);
                }
            }
        }
        points
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{write::GzEncoder, Compression};
    use std::io::Write;

    fn fixture() -> Vec<u8> {
        let mut bytes = vec![0u8; 352 + 27];
        bytes[..4].copy_from_slice(&348i32.to_le_bytes());
        for index in [40, 42, 44, 46] {
            bytes[index] = 3;
        }
        bytes[70] = 2;
        bytes[72] = 8;
        bytes[254] = 1;
        for (offset, value) in [(108, 352f32), (280, -1.), (300, 1.), (320, 1.)] {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        bytes[344..348].copy_from_slice(b"n+1\0");
        bytes[352 + 12] = 200;
        bytes[352 + 14] = 100;
        bytes
    }

    fn read(bytes: &[u8], compressed: bool) -> Result<Volume> {
        let extension = if compressed { "nii.gz" } else { "nii" };
        let directory = std::env::temp_dir().join(format!(
            "bt-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir(&directory)?;
        let path = directory.join(format!("test.{extension}"));
        if compressed {
            let mut writer = GzEncoder::new(std::fs::File::create(&path)?, Compression::fast());
            writer.write_all(bytes)?;
            writer.finish()?;
        } else {
            std::fs::write(&path, bytes)?;
        }
        let result = Volume::load(&path, 75);
        std::fs::remove_file(path)?;
        std::fs::remove_dir(directory)?;
        result
    }

    #[test]
    fn flips_left_handed_sform_and_reads_gzip() {
        let plain = read(&fixture(), false).unwrap();
        let zipped = read(&fixture(), true).unwrap();
        assert_eq!(plain.data, zipped.data);
        assert_eq!(plain.data[index(174, 118, 80)], 255);
        assert_eq!(plain.data[index(22, 118, 80)], 127);
        assert_eq!(plain.data[index(98, 118, 80)], 0);
    }

    #[test]
    fn rejects_invalid_geometry() {
        for (offset, value, reason) in [
            (40, 4, "3D"),
            (254, 0, "spatial transform"),
            (70, 32, "scalar"),
        ] {
            let mut bytes = fixture();
            bytes[offset] = value;
            assert!(read(&bytes, false)
                .err()
                .unwrap()
                .to_string()
                .contains(reason));
        }
        let mut bytes = fixture();
        bytes[280..284].fill(0);
        assert!(read(&bytes, false)
            .err()
            .unwrap()
            .to_string()
            .contains("Singular"));
    }

    #[test]
    fn rejects_empty_or_truncated_data() {
        let mut bytes = fixture();
        bytes[352..].fill(0);
        assert!(read(&bytes, false)
            .err()
            .unwrap()
            .to_string()
            .contains("positive"));
        assert!(read(&bytes[..100], true).is_err());
    }
}
