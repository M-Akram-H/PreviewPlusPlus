This version runs on all common Linux distributions, imports files into your workspace, and zooms to where you point.

## Install or update

**If you have 0.4.0 or 0.4.1,** the app offers this version by itself within a day, or at once with Settings → Updates → Check Now.

**Windows 10 and 11:** download `previewplusplus-0.5.0-x86_64-setup.exe` below and open it. It needs no administrator. It isn't signed, so Windows may say that it “protected your PC”: choose “More info”, then “Run anyway”.

**Any Linux** (Ubuntu 22.04, Linux Mint 21, Debian 12, Fedora 36 and everything newer, Arch, openSUSE Tumbleweed): download `previewplusplus-x86_64.AppImage` below. There is nothing to install. Allow it to run, and open it:

```bash
chmod +x previewplusplus-x86_64.AppImage
./previewplusplus-x86_64.AppImage
```

“Add to the App Menu” on its start page then puts it into your menu.

**Fedora 45, as a package:**

```bash
sudo dnf install https://github.com/M-Akram-H/PreviewPlusPlus-Rust/releases/download/fedora-v0.5.0/previewplusplus-0.5.0-1.fc45.x86_64.rpm
```

**If you have 0.3.3 or older, please install this version by hand, once.** The project moved to a new address, and older versions don't know it. From 0.4.0 on, the app offers new versions by itself again. Your notes, tabs and settings stay.

All of them are for Intel and AMD computers (x86-64). `SHA256SUMS` contains their checksums.

## New

- **AppImage:** one file that runs on all common Linux distributions, and updates itself.
- **Import Files…** and **Import Folder…** copy whatever you choose into your workspace. You find them with a right-click in the file list and in the File menu. The originals stay where they are.

## Fixed

- Zooming with the mouse wheel or the touchpad goes to where the pointer is, in PDFs, pictures and PDFs inside notes. Keys and buttons keep the middle of the view.
- On Linux, the window no longer stays black when the graphics card is switched off in the settings or does not work.
- Pages of a PDF inside a note are where they belong, and no longer a little too low.
- A right-click on an empty part of the window no longer offers “Back” and “Reload”, which belong to a browser.
- Notes you have left no longer keep working in the background. That saves memory and power when you go through many files in one tab.

## Known limits

- The Windows version and the AppImage are new. If something looks or works differently from what you expect, please open an issue.
- On Windows, files can be copied from the app's list into the Explorer, but not dragged there.
- Saving rewrites the PDF, so a digital signature in it is no longer valid afterwards. Encrypted PDFs are read-only.
- On Fedora, pictures from phones (HEIC) also need `libheif-freeworld` from RPM Fusion.
- What differs from the macOS app is listed in [PARITY.md](https://github.com/M-Akram-H/PreviewPlusPlus-Rust/blob/fedora-v0.5.0/rust/PARITY.md).

The source code is under GPL-3.0-or-later. The licenses of the libraries inside are installed with the app.
