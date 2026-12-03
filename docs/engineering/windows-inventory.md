# What the Windows installer holds (for SignPath, 2026-12-03)

SignPath Foundation reviews the dependency inventory before it signs
anything (platforms.md, "Signing"). This is every file with code in
Crake 0.20.1's two installers, `crake-setup-0.20.1.exe` (x64) and
`crake-setup-0.20.1-arm64.exe`. It was read on 2026-12-03 from the
published installers: each file listed with 7-Zip, each signature read
from its own Authenticode block (a catalog's from the catalog). A
release that changes what the installer holds changes this file too.

What Crake asks SignPath to sign: Crake's own three programs, the
uninstaller and the installer. Everything else is shipped as its
makers released it, or, for openconnect, built from its release with
one documented change; none of it gets Crake's signature.

## Crake's own (to be signed by SignPath)

| File | What it is | Licence | Built from |
|---|---|---|---|
| `crake.exe` | The app: tray, windows, notifications | GPL-3.0-or-later | This repository, by `release.yml` on GitHub Actions |
| `craked.exe` | The service: tunnels, routes, DNS, log | GPL-3.0-or-later | The same |
| `crake-hook.exe` | openconnect's script; hands its details to craked | GPL-3.0-or-later | The same |
| `uninstall.exe`, the installer | NSIS's stub with Crake's script (`packaging/windows/crake.nsi`) and NSIS's plugins nsDialogs, System and nsExec | zlib (NSIS) | Debian's `nsis` package, run by `scripts/build-windows-installer.sh` |

## openconnect 9.12 (unsigned, built by Crake)

Built from openconnect's release tarball,
https://www.infradead.org/openconnect/download/openconnect-9.12.tar.gz,
with one change: `scripts/windows/openconnect-unbuffered.c` (its output
isn't buffered, so craked sees each line as it's written). x64 is
cross-built in a Fedora 44 container (`scripts/build-openconnect-windows.sh`),
ARM64 natively in MSYS2's CLANGARM64 environment on a Windows ARM64
runner (`scripts/build-openconnect-windows-arm64.sh`). `SOURCE.txt` and
`openconnect-LICENSE.txt` sit beside it in the installer. SignPath said
on 2026-12-02 a modified openconnect may ship unsigned, documented and
open source. It opens its tunnel on the tap-windows6 adapter craked
makes (no Wintun since 0.20.1).

| File | Licence | x64 | ARM64 |
|---|---|---|---|
| `openconnect.exe`, `libopenconnect-5.dll` (x64; linked in on ARM64) | LGPL-2.1 | 9.12 | 9.12 |
| `libgnutls-30.dll` (TLS) | LGPL-2.1-or-later | 3.8.13 | 3.8.14 |
| `libnettle`, `libhogweed` (GnuTLS's crypto) | LGPL-3.0-or-later or GPL-2.0-or-later | -8, -6 | 4.0 (-9, -7) |
| `libgmp-10.dll` | LGPL-3.0-or-later or GPL-2.0-or-later | yes | yes |
| `libtasn1-6.dll` | LGPL-2.1-or-later | yes | yes |
| `libxml2` (gateway's XML) | MIT | -2 | -16 |
| `zlib1.dll` | Zlib | 1.3.2 | 1.4 |
| `libz-1.dll` | Zlib | | 1.4 |
| `iconv.dll` (win-iconv) | Public domain | yes | |
| `libiconv-2.dll` | LGPL-2.1-or-later | | 1.19.1 |
| `libgcc_s_seh-1.dll` (GCC's runtime) | GPL-3.0 with the GCC Runtime Library Exception | yes | |
| `libwinpthread-1.dll` (mingw-w64) | MIT and BSD | yes | |
| `libp11-kit-0.dll` | BSD-3-Clause | | 0.26.6 |
| `libidn2-0.dll` | LGPL-3.0-or-later or GPL-2.0-or-later | | yes |
| `libunistring-5.dll` | LGPL-3.0-or-later or GPL-2.0-or-later | | 1.5 |
| `libintl-8.dll` (gettext) | LGPL-2.1-or-later | | yes |
| `libbrotli*` (3 files), `libzstd.dll`, `libffi-8.dll` | MIT; BSD-3-Clause or GPL-2.0; MIT | | yes |

"yes": shipped, but its version isn't in the file. These libraries
are Fedora 44's `mingw64-*` packages (x64) and MSYS2's `clangarm64`
packages (ARM64) as they were on the build's day; the build doesn't
record which versions it took (not-now.md, "SignPath").

## OpenVPN 2.7.8 (unsigned by Crake, unmodified, signed by its makers)

Taken from OpenVPN's own MSIs, `OpenVPN-2.7.8-I001-amd64.msi` and
`-arm64.msi` from build.openvpn.net, and tap-windows6 9.27.0's
`dist.win10.zip` from its GitHub release, each pinned by SHA-256 in
`scripts/fetch-openvpn-windows.sh`.

| File | Licence | Signed by |
|---|---|---|
| `openvpn.exe` 2.7.8, `tapctl.exe` 2.7.8 | GPL-2.0 (with OpenSSL's exception) | OpenVPN Inc. (DigiCert) |
| `libssl-3`, `libcrypto-3` (OpenSSL 3.6.5) | Apache-2.0 | OpenVPN Inc. |
| `libpkcs11-helper-1.dll` 1.31 | BSD-3-Clause | OpenVPN Inc. |
| `vcruntime140.dll` | Microsoft's Visual C++ redistributable licence | Microsoft Corporation |
| `tap-windows6/` 9.27.0: `tap0901.sys`, `.cat`, `OemVista.inf` | GPL-2.0 | Microsoft Windows Hardware Compatibility Publisher |
| `ovpn-dco/Win10`, `Win11`: `ovpn-dco.sys`, `.cat`, `.inf` | MIT | The catalogs: Microsoft Windows Hardware Compatibility Publisher |

## What talks to the network

SignPath reviews a VPN client's network functions. In short (the
website's "What stays, and what goes" says it for users):
- openconnect and OpenVPN connect only to the gateways the person sets up.
- craked sends the person's DNS questions for internal names to a
  tunnel's DNS, through that tunnel, and probes a host that didn't
  answer directly through each tunnel it may use.
- crake asks `packages.dorhawk.software` once a day whether there's a
  newer Crake (Windows has no package manager that would). Settings →
  General switches it off.
- Nothing else: no account, no telemetry, no crash reports.
