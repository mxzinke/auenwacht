#!/bin/bash
# Models the beasts anew:  tierwesen.sh schaf hund ...   Needs the net only the first time.
set -eu
cd "$(dirname "$0")"
exec uv run --offline --no-project --python 3.12 --with numpy==2.5.5 --with scipy==1.18.1 --with pillow==13.0.0 --with numba==0.68.1 --with scikit-image==0.26.0 --with xatlas --with fast-simplification python tierwesen.py "$@"
