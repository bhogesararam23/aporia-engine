#!/usr/bin/env python3
"""What else stands beside the archives of a release: wheels for `pip` and `uv`, and a formula for Homebrew.

usage: package.py wheel VERSION TARGET ARCHIVE FOLDER     the program of an archive as a wheel
       package.py formula VERSION SHA256SUMS FOLDER       a formula that installs the archives
"""
import base64
import hashlib
import pathlib
import re
import stat
import sys
import tarfile
import zipfile

REPOSITORY = "https://github.com/bhogesararam23/aporia-engine"
# `aporia` is somebody else's on PyPI. The command is called so all the same.
DISTRIBUTION = "aporia_engine"
SUMMARY = "Is it true for every input? Models of quantities, proven or refuted."

# The archives are built on Ubuntu 22.04, whose glibc is 2.35, and for macOS 11 and later.
PLATFORMS = {
    "x86_64-unknown-linux-gnu": "manylinux_2_35_x86_64",
    "aarch64-unknown-linux-gnu": "manylinux_2_35_aarch64",
    "aarch64-apple-darwin": "macosx_11_0_arm64",
    "x86_64-pc-windows-msvc": "win_amd64",
}


def program(archive):
    """The program in an archive, and its name."""
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as z:
            name = next(n for n in z.namelist() if re.fullmatch(r"[^/\\]+[/\\]aporia\.exe", n))
            return "aporia.exe", z.read(name)
    with tarfile.open(archive) as t:
        name = next(n for n in t.getnames() if re.fullmatch(r"[^/]+/aporia", n))
        return "aporia", t.extractfile(name).read()


def wheel(version, target, archive, folder):
    platform = PLATFORMS[target]
    name, binary = program(pathlib.Path(archive))
    info = f"{DISTRIBUTION}-{version}.dist-info"
    readme = f"{SUMMARY}\n\nThis wheel holds the program `aporia` and no Python. See {REPOSITORY}\n"
    files = {
        f"{DISTRIBUTION}-{version}.data/scripts/{name}": binary,
        f"{info}/METADATA": (
            f"Metadata-Version: 2.4\nName: {DISTRIBUTION.replace('_', '-')}\nVersion: {version}\nSummary: {SUMMARY}\n"
            f"License-Expression: MIT\nLicense-File: LICENSE\nProject-URL: Source, {REPOSITORY}\nRequires-Python: >=3.8\n"
            f"Description-Content-Type: text/markdown\n\n{readme}"
        ).encode(),
        f"{info}/licenses/LICENSE": (pathlib.Path(__file__).resolve().parents[2] / "LICENSE").read_bytes(),
        f"{info}/WHEEL": f"Wheel-Version: 1.0\nGenerator: aporia-package\nRoot-Is-Purelib: false\nTag: py3-none-{platform}\n".encode(),
    }
    record = "".join(
        f"{path},sha256={base64.urlsafe_b64encode(hashlib.sha256(data).digest()).rstrip(b'=').decode()},{len(data)}\n"
        for path, data in files.items()
    )
    files[f"{info}/RECORD"] = f"{record}{info}/RECORD,,\n".encode()
    out = pathlib.Path(folder, f"{DISTRIBUTION}-{version}-py3-none-{platform}.whl")
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for path, data in files.items():
            # The same bytes give the same wheel, whenever it is made.
            entry = zipfile.ZipInfo(path, (1980, 1, 1, 0, 0, 0))
            entry.compress_type = zipfile.ZIP_DEFLATED
            entry.create_system = 3
            entry.external_attr = (stat.S_IFREG | (0o755 if "/scripts/" in path else 0o644)) << 16
            z.writestr(entry, data)
    print(out)


FORMULA = """class Aporia < Formula
  desc "Is it true for every input? Models of quantities, proven or refuted"
  homepage "{repository}"
  version "{version}"
  license "MIT"

  on_macos do
    depends_on arch: :arm64
    url "{base}/aporia-aarch64-apple-darwin.tar.gz"
    sha256 "{mac}"
  end

  on_linux do
    depends_on "openssl@3"
    on_arm do
      url "{base}/aporia-aarch64-unknown-linux-gnu.tar.gz"
      sha256 "{linux_arm}"
    end
    on_intel do
      url "{base}/aporia-x86_64-unknown-linux-gnu.tar.gz"
      sha256 "{linux_intel}"
    end
  end

  def install
    bin.install "aporia"
  end

  test do
    system bin/"aporia", "new", "first"
    assert_match "PROVEN for every input", shell_output("#{{bin}}/aporia prove first.ap")
  end
end
"""


def formula(version, sums, folder, base=None):
    known = {}
    for line in pathlib.Path(sums).read_text(encoding="utf-8").splitlines():
        digest, name = line.split(maxsplit=1)
        known[name.lstrip("*")] = digest
    of = lambda target: known[f"aporia-{target}.tar.gz"]
    text = FORMULA.format(
        repository=REPOSITORY,
        version=version,
        base=base or f"{REPOSITORY}/releases/download/v{version}",
        mac=of("aarch64-apple-darwin"),
        linux_arm=of("aarch64-unknown-linux-gnu"),
        linux_intel=of("x86_64-unknown-linux-gnu"),
    )
    out = pathlib.Path(folder, "aporia.rb")
    out.write_text(text, encoding="utf-8", newline="\n")
    print(out)


if __name__ == "__main__":
    words = sys.argv[1:]
    what = {"wheel": (wheel, 5), "formula": (formula, 4)}
    if not words or words[0] not in what or len(words) not in (what[words[0]][1], what[words[0]][1] + (words[0] == "formula")):
        sys.exit(__doc__)
    what[words[0]][0](*words[1:])
