Zooming no longer flickers, and long notes and programs stay smooth on slow computers.

## Install or update

**If you have 0.4.0 or newer,** the app offers this version by itself within a day, or at once with Settings → Updates → Check Now.

**Windows 10 and 11:** download `previewplusplus-0.5.1-x86_64-setup.exe` below and open it. It needs no administrator. It isn't signed, so Windows may say that it “protected your PC”: choose “More info”, then “Run anyway”.

**Any Linux** (Ubuntu 22.04, Linux Mint 21, Debian 12, Fedora 36 and everything newer, Arch, openSUSE Tumbleweed): download `previewplusplus-x86_64.AppImage` below. There is nothing to install. Allow it to run, and open it:

```bash
chmod +x previewplusplus-x86_64.AppImage
./previewplusplus-x86_64.AppImage
```

“Add to the App Menu” on its start page then puts it into your menu.

**Fedora 45, as a package:**

```bash
sudo dnf install https://github.com/M-Akram-H/PreviewPlusPlus-Rust/releases/download/fedora-v0.5.1/previewplusplus-0.5.1-1.fc45.x86_64.rpm
```

**If you have 0.3.3 or older, please install this version by hand, once.** The project moved to a new address, and older versions don't know it. From 0.4.0 on, the app offers new versions by itself again. Your notes, tabs and settings stay.

All of them are for Intel and AMD computers (x86-64). `SHA256SUMS` contains their checksums.

## Fixed

- **Zooming no longer flickers,** in PDFs, pictures and PDFs inside notes. The page stays on the screen and grows under the pointer, and becomes sharp as soon as you rest.
- Zooming in and out by the same number of steps leads back to the size from before.
- A picture that fits into the window stands still. Before, its scroll bars could come and go.

## Faster

- **Code:** on Linux, long programs scroll several times as fast, and typing in them no longer lags.
- **Notes with many formulas** open sooner, and typing, scrolling and changing tabs in them takes less time.
- **Long notes:** every key needs less work, and the rest of it waits until you pause.
- **Computers without a graphics card:** the small bars on top of a document are solid instead of glass, so scrolling is faster.

## Known limits

- The Windows version and the AppImage are new. If something looks or works differently from what you expect, please open an issue.
- On Windows, files can be copied from the app's list into the Explorer, but not dragged there.
- Saving rewrites the PDF, so a digital signature in it is no longer valid afterwards. Encrypted PDFs are read-only.
- On Fedora, pictures from phones (HEIC) also need `libheif-freeworld` from RPM Fusion.
- What differs from the macOS app is listed in [PARITY.md](https://github.com/M-Akram-H/PreviewPlusPlus-Rust/blob/fedora-v0.5.1/rust/PARITY.md).

The source code is under GPL-3.0-or-later. The licenses of the libraries inside are installed with the app.
