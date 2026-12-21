"""Integrity checks for the two ad-hoc signed universal binaries.

This checks build output without a signing identity. It makes no claim about
Gatekeeper acceptance or notarization. On a Mac use codesign --verify as well.
Layout reference https://github.com/apple-oss-distributions/xnu/blob/main/osfmk/kern/cs_blobs.h
"""
import hashlib
from pathlib import Path
import plistlib
import struct
import subprocess
import sys


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def check_binary(signer, path):
    raw = path.read_bytes()
    magic, count = struct.unpack_from(">II", raw)
    require(magic == 0xCAFEBABE and count == 2, "Universal binary expected")
    targets = {0x01000007: "x86_64", 0x0100000C: "arm64"}
    app = path.parent.name == "MacOS"
    for index in range(count):
        arch, _, base, size, _ = struct.unpack_from(">5I", raw, 8 + index * 20)
        name = targets.pop(arch)
        data = memoryview(raw)[base:base + size]
        cd = subprocess.check_output(
            [signer, "extract", "-C", "/dev/null", "--universal-index", str(index),
             "code-directory-raw", str(path)]
        )
        magic, length, _, flags, start, ident, special, n, limit, width, algorithm, _, shift = (
            struct.unpack_from(">9I4B", cd)
        )
        require(magic == 0xFADE0C02 and length == len(cd), "Invalid CodeDirectory")
        require(flags & 2 and algorithm == 2 and width == 32, "Expected ad-hoc SHA-256")
        identity = cd[ident:].split(b"\0", 1)[0].decode()
        expected = "io.github.mxzinke.auenwacht" + ("" if app else ".lan")
        require(identity == expected, f"Wrong identifier {identity}")
        page = 1 << shift
        require(0 < limit <= size and n == (limit+page-1)//page, "Wrong page count")
        for i in range(n):
            digest = hashlib.sha256(data[i*page:min(limit, (i+1)*page)]).digest()
            require(digest == cd[start+i*width:start+(i+1)*width], f"{name} page {i}")
        if app:
            contents = path.parents[1]
            for slot, filename in [(1, "Info.plist"), (3, "_CodeSignature/CodeResources")]:
                digest = hashlib.sha256((contents / filename).read_bytes()).digest()
                offset = start - slot * width
                require(special >= slot and cd[offset:offset+width] == digest, filename)
            resources = plistlib.loads((contents / "_CodeSignature/CodeResources").read_bytes())
            for resource, record in resources["files2"].items():
                require(hashlib.sha256((contents / resource).read_bytes()).digest() == record["hash2"], resource)
        print(f"{path.name} {name} · {n} pages · {identity} · OK")


if __name__ == "__main__":
    for binary in sys.argv[2:]:
        check_binary(sys.argv[1], Path(binary))
