# Publishing a version

Installed apps look at the releases of `M-Akram-H/PreviewPlusPlus-Rust` on GitHub once a day. They find a
version only if the names below are exactly right. GitHub builds the packages and gets the names right by
itself, so what is left to do is short.

## 1. Raise the version

The number has three parts, such as `0.4.0`, and stands in four places:

- `version` in `rust/Cargo.toml`
- `rust/Cargo.lock`, which `cargo check` updates
- `Version` in `rust/packaging/fedora/previewplusplus.spec`
- a new entry at the top of `%changelog` in the same file

Then write what is new into [RELEASE_NOTES.md](RELEASE_NOTES.md), and replace what it says about the
version before.

## 2. Push, and wait for the checks

Every push to `main` runs all tests on Linux and Windows. It also builds both packages, installs each on a
fresh system, and opens the Windows app there. Pictures of that are under “Artifacts”, as `windows-looks`.

## 3. Publish

On GitHub, choose **Actions**, **Release**, **Run workflow**. It builds the packages once more, tries them,
and prepares the release with them, as a **draft**. Nobody is offered a draft.

Look at it under **Releases**, try the packages from it, and press **Publish release** when they are fine. That
also makes the tag, such as `fedora-v0.4.0`.

## The names

| What | Exactly | Otherwise |
| :--- | :--- | :--- |
| Tag | `fedora-vX.Y.Z` | the release is not seen |
| Package for Fedora | `previewplusplus-X.Y.Z-N.fcNN.x86_64.rpm` | the app on Fedora offers only the download page |
| Installer for Windows | `previewplusplus-X.Y.Z-x86_64-setup.exe` | the app on Windows offers only the download page |

- **Why the tag says “fedora”** although the release is for Windows as well: versions that people have
  installed look for nothing else.
- **The repository's name** is part of the app (`REPOSITORY` in `crates/update/src/lib.rs`). When it
  changed, versions up to 0.3.3 lost sight of new releases. If it ever has to change again, publish a
  version that knows the new name first.
- **Pre-releases** are offered like all others. Mark them on GitHub, not in the tag: `fedora-v0.4.0-rc1`
  is not seen.
- **Another Fedora:** add its package to the same release. Everyone gets the one for their system, or
  else the newest one for an earlier Fedora.
- **The checksum** the app compares with is calculated by GitHub. `SHA256SUMS` is for people.
- **A broken version** is best followed by a higher one. Deleting it only helps those who do not have
  it yet, because the app never goes back.

## Building the packages yourself

For Fedora, with Docker on any system:

```bash
docker build --file packaging/fedora/Dockerfile --output packages .
```

For Windows, on Windows, with [Rust](https://rustup.rs) and NSIS (`winget install NSIS.NSIS`):

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\build.ps1
```

`packaging\windows\try.ps1` then installs it, uses it and removes it again. It is meant for a virtual
machine, because it also removes a Preview++ that is installed already.

## Look at the result

`cargo test -p update --test live -- --ignored` asks the real GitHub whether the newest release has a
package and checksums, and downloads one file.

## What signing would add

Today the app trusts GitHub: whoever can publish there can reach every installed app. A signature
with a key that is not on GitHub would close that gap, and Windows would no longer warn about the
installer. It is not set up.
