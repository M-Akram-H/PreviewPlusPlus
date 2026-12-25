This version fixes the flickering in the library of diagrams.

## Install or update

**If you have 0.4.0,** the app offers this version by itself within a day, or at once with Settings → Updates → Check Now.

**Windows 10 and 11:** download `previewplusplus-0.4.1-x86_64-setup.exe` below and open it. It needs no administrator. It isn't signed, so Windows may say that it “protected your PC”: choose “More info”, then “Run anyway”.

**Fedora 45:**

```bash
sudo dnf install https://github.com/M-Akram-H/PreviewPlusPlus-Rust/releases/download/fedora-v0.4.1/previewplusplus-0.4.1-1.fc45.x86_64.rpm
```

**If you have 0.3.3 or older, please install this version by hand, once.** The project moved to a new address, and older versions don't know it. From 0.4.0 on, the app offers new versions by itself again. Your notes, tabs and settings stay.

Both are for Intel and AMD computers (x86-64). `SHA256SUMS` contains their checksums.

## Fixed

- The app no longer jumps when the library of diagrams is opened for the first time, or while you write a diagram in a note.
- After a change of the tab, the library no longer shows the pictures of the last tab for a moment.

New in 0.4.0 were the version for Windows, the code editor and the library of diagrams: [everything about it](https://github.com/M-Akram-H/PreviewPlusPlus-Rust/releases/tag/fedora-v0.4.0).

## Known limits

- The Windows version is new. If something looks or works differently from what you expect, please open an issue.
- On Windows, files can be copied from the app's list into the Explorer, but not dragged there.
- Saving rewrites the PDF, so a digital signature in it is no longer valid afterwards. Encrypted PDFs are read-only.
- On Fedora, pictures from phones (HEIC) also need `libheif-freeworld` from RPM Fusion.
- What differs from the macOS app is listed in [PARITY.md](https://github.com/M-Akram-H/PreviewPlusPlus-Rust/blob/fedora-v0.4.1/rust/PARITY.md).

The source code is under GPL-3.0-or-later. The licenses of the libraries inside are installed with the app.
