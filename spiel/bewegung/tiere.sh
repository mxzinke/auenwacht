#!/bin/bash
# Only the beasts, quickly: skins from vorlage/tiere.npz, all clips, all checks.
set -eu
cd "$(dirname "$0")"
exec uv run --offline --no-project --python 3.12 --with numpy==2.5.5 --with scipy==1.18.1 --with pillow==13.0.0 python tiere.py
