#!/bin/bash
set -eu
cd "$(dirname "$0")"
exec uv run --no-project --python 3.12 --with numpy==2.5.5 --with scipy==1.18.1 --with pillow==13.0.0 python bewegung.py
