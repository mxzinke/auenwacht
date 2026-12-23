"""Integrity checks for the ad-hoc signed universal Mac app and host.

Every Mach-O in the bundle and the standalone host must hold both slices, each
with an ad-hoc SHA-256 signature over every page. Each nested bundle must seal
its Info.plist and resources. This makes no claim about Gatekeeper acceptance
or notarization. On a Mac use codesign --verify as well.
Layout reference https://github.com/apple-oss-distributions/xnu/blob/main/osfmk/kern/cs_blobs.h
"""
import hashlib
import os
from pathlib import Path
import plistlib
import struct
import subprocess
import sys

ARCHS = {0x01000007: "x86_64", 0x0100000C: "arm64"}
RUNTIME = 0x10000
IDENTITIES = {"Auenwacht": "io.github.mxzinke.auenwacht", "auenwacht-lan": "io.github.mxzinke.auenwacht.lan"}


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def magic(path):
    with open(path, "rb") as f:
        return f.read(4)


def bundle_of(path):
    """Info.plist and CodeResources sealed by a bundle's main executable."""
    contents = path.parent.parent
    if path.parent.name == "MacOS" and contents.name == "Contents":
        if plistlib.loads((contents / "Info.plist").read_bytes()).get("CFBundleExecutable") != path.name:
            return None
        return contents, contents / "Info.plist", contents / "_CodeSignature/CodeResources"
    if path.parent.parent.name == "Versions" and path.parents[2].name == path.name + ".framework":
        version = path.parent
        return version, version / "Resources/Info.plist", version / "_CodeSignature/CodeResources"
    return None


def check_binary(signer, path):
    raw = path.read_bytes()
    kind, count = struct.unpack_from(">II", raw)
    require(kind == 0xCAFEBABE and count == 2, f"{path} is not universal")
    sealed = bundle_of(path)
    flags_seen = set()
    for index in range(count):
        arch, _, base, size, _ = struct.unpack_from(">5I", raw, 8 + index * 20)
        name = ARCHS[arch]
        data = memoryview(raw)[base:base + size]
        cd = subprocess.check_output(
            [signer, "extract", "-C", "/dev/null", "--universal-index", str(index),
             "code-directory-raw", str(path)]
        )
        kind, length, _, flags, start, ident, special, n, limit, width, algorithm, _, shift = (
            struct.unpack_from(">9I4B", cd)
        )
        require(kind == 0xFADE0C02 and length == len(cd), f"{path} invalid CodeDirectory")
        require(flags & 2 and algorithm == 2 and width == 32, f"{path} expected ad-hoc SHA-256")
        identity = cd[ident:].split(b"\0", 1)[0].decode()
        expected = IDENTITIES.get(path.name)
        require(expected is None or identity == expected, f"Wrong identifier {identity}")
        page = 1 << shift
        require(0 < limit <= size and n == (limit + page - 1) // page, f"{path} wrong page count")
        for i in range(n):
            digest = hashlib.sha256(data[i * page:min(limit, (i + 1) * page)]).digest()
            require(digest == cd[start + i * width:start + (i + 1) * width], f"{path} {name} page {i}")
        if sealed:
            _, info, resources = sealed
            for slot, filename in [(1, info), (3, resources)]:
                digest = hashlib.sha256(filename.read_bytes()).digest()
                offset = start - slot * width
                require(special >= slot and cd[offset:offset + width] == digest, f"{path} seals {filename}")
        flags_seen.add("runtime" if flags & RUNTIME else "plain")
    return identity, "/".join(sorted(flags_seen))


def check_resources(root, resources):
    record = plistlib.loads(resources.read_bytes())
    count = 0
    for resource, entry in record["files2"].items():
        target = root / resource
        if "hash2" in entry:
            require(hashlib.sha256(target.read_bytes()).digest() == entry["hash2"], f"{target} changed")
            count += 1
        elif "symlink" in entry:
            require(os.readlink(target) == entry["symlink"], f"{target} link changed")
    return count


def check(signer, path):
    if path.suffix == ".app":
        binaries = [p for p in sorted(path.rglob("*")) if p.is_file() and not p.is_symlink()
                    and magic(p) in (b"\xca\xfe\xba\xbe", b"\xcf\xfa\xed\xfe")]
    else:
        binaries = [path]
    for binary in binaries:
        identity, flags = check_binary(signer, binary)
        sealed = bundle_of(binary)
        files = f" · {check_resources(sealed[0], sealed[2])} files sealed" if sealed else ""
        print(f"{binary.relative_to(path.parent)} · x86_64+arm64 · {identity} · {flags}{files} · OK")


if __name__ == "__main__":
    for target in sys.argv[2:]:
        check(sys.argv[1], Path(target))
