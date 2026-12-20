"""Regenerate the embedded ICBM 2009a surface with numpy, scipy and nibabel."""
import gzip
from hashlib import sha256
from pathlib import Path
from urllib.request import urlretrieve

import nibabel as nib
import numpy as np
from scipy.ndimage import binary_erosion, binary_fill_holes, gaussian_filter

checksums = {
    "gm": "97a5ca69bd24db37a9cb7b32525e1733a209af904129bf1cd36da06d24243bed",
    "wm": "382d92812de4744f9c86c7a0e4f680dc317a0a50e4da1f0153618a6798c7b7db",
    "t1": "421a10e872fd6cadae7f61d358dffbcc1795a497d61ee76c5dda2503e1a1e9e6",
}
volume = 0
for tissue in ("gm", "wm", "t1"):
    path = Path(tissue + ".nii.gz")
    if not path.exists():
        urlretrieve("https://raw.githubusercontent.com/nilearn/nilearn/main/nilearn/datasets/"
                    f"data/mni_icbm152_{tissue}_tal_nlin_sym_09a_converted.nii.gz", path)
    if sha256(path.read_bytes()).hexdigest() != checksums[tissue]:
        raise ValueError(f"Unexpected atlas file: {path}")
    image = nib.load(path)
    assert image.shape == (197, 233, 189) and nib.aff2axcodes(image.affine) == ("R", "A", "S")
    if tissue == "t1":
        anatomy = image.get_fdata(dtype=np.float32)
    else:
        volume = volume + image.get_fdata(dtype=np.float32) / 255

field = gaussian_filter(volume, 0.65)
solid = field > 0.74
cut = np.where(binary_fill_holes(field > 0.28), anatomy, 0).astype("u1")
Path(__file__).with_name("atlas.gz").write_bytes(gzip.compress(cut.tobytes(), mtime=0))
shell = solid & ~binary_erosion(solid)
positions = np.array(np.where(shell)).T
normal = -np.array([axis[shell] for axis in np.gradient(gaussian_filter(field, 1.3))]).T
normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-6)
ambient = 1 - gaussian_filter(field, 5)[shell]
np.column_stack([positions, 128 + normal * 126, ambient * 255]).round().astype("u1").tofile(
    Path(__file__).with_name("brain.bin"))
