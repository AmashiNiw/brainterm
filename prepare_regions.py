"""Transfer the TemplateFlow Mindboggle DKT31 labels to the demo's ICBM grid."""
import gzip
from hashlib import sha256
from pathlib import Path
from urllib.request import urlretrieve

import numpy as np
import SimpleITK as sitk
from scipy.ndimage import gaussian_filter

base = "tpl-MNI152NLin2009cAsym"
source = f"https://templateflow.s3.amazonaws.com/{base}/{base}_"


def load(name, digest):
    path = Path(name + ".nii.gz")
    if not path.exists() and name != "t1":
        urlretrieve(source + path.name, path)
    if sha256(path.read_bytes()).hexdigest() != digest:
        raise ValueError(f"Unexpected {path}. Run prepare.py first.")
    return sitk.ReadImage(str(path))


fixed = load("t1", "421a10e872fd6cadae7f61d358dffbcc1795a497d61ee76c5dda2503e1a1e9e6")
moving = load("res-01_T1w", "0eccb9ade99842f6ccb88dfa7a6c9f5df7cb78637757084ec6372c85146e9b84")
labels = load("atlas-DKT31_res-2_dseg", "c4a4a6ae74ec8394f1fa1abd577e083740e8eff9774b2b7a628b8a7ca2c95707")

reference = sitk.Shrink(sitk.Cast(fixed, sitk.sitkFloat32), [2]*3)
aligned = sitk.Resample(moving, reference, sitk.Transform(), sitk.sitkLinear, 0, sitk.sitkFloat32)
matched = sitk.HistogramMatching(aligned, reference, 256, 12, True)
registration = sitk.DiffeomorphicDemonsRegistrationFilter()
registration.SetNumberOfIterations(24)
registration.SetStandardDeviations(1.5)
field = registration.Execute(reference, matched)
transform = sitk.DisplacementFieldTransform(field)
warped = sitk.Resample(labels, fixed, transform, sitk.sitkNearestNeighbor)
grid = sitk.GetArrayFromImage(warped).T
records = []
for code in (10, 11, 12, 13, 16, 17, 18, 49, 50, 51, 52, 53, 54):
    coords = np.argwhere(grid == code)
    lower, upper = np.maximum(0, coords.min(0)-5), coords.max(0)+6
    crop = grid[tuple(map(slice, lower, upper))]
    smooth = gaussian_filter((crop == code).astype(float), 1.4)
    normals = -np.stack(np.gradient(smooth), axis=-1)[tuple((coords-lower).T)]
    normals /= np.maximum(np.linalg.norm(normals, axis=1, keepdims=True), 1e-6)
    records.append(np.column_stack([np.full(len(coords), code), coords, 128 + 126*normals]))
    print(code, len(coords), (coords.mean(0) - [98,134,72]).round(1))
packed = np.concatenate(records).round().astype("u1").tobytes()
Path(__file__).with_name("regions.gz").write_bytes(gzip.compress(packed, mtime=0))
