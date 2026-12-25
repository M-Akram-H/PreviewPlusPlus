Preview++ now runs on **Windows**, and has a small **code editor** for any language.

## Install or update

**Windows 10 and 11:** download `previewplusplus-0.4.0-x86_64-setup.exe` below and open it. It needs no administrator. It isn't signed, so Windows may say that it “protected your PC”: choose “More info”, then “Run anyway”.

**Fedora 45:**

```bash
sudo dnf install https://github.com/M-Akram-H/PreviewPlusPlus-Rust/releases/download/fedora-v0.4.0/previewplusplus-0.4.0-1.fc45.x86_64.rpm
```

**If you have 0.3.3 or older, please install this version by hand, once.** The project moved to a new address, and older versions don't know it. From 0.4.0 on, the app offers new versions by itself again. Your notes, tabs and settings stay.

Both are for Intel and AMD computers (x86-64). `SHA256SUMS` contains their checksums.

## New

- **Windows:** the whole app with an installer, PowerShell in the terminal, text recognition by Windows itself, “Open with”, updates from inside the app, and `ppp` in every terminal.
- **Code editor:** Python, Rust, JavaScript, C, shell scripts, configuration files and everything else that is text opens in colour and with line numbers. It keeps the file's tabs or spaces, line ends and encoding. Indent with Tab, comment with Ctrl+/, duplicate with Ctrl+D, move lines with Alt+↑ and Alt+↓, go to a line with Ctrl+G. “New Document…” makes files of any kind.
- **Diagrams without knowing Mermaid:** choose from a library with pictures, or write `/` and a word such as `/flowchart` or `/decision`. Building blocks fit themselves into your diagram, Tab goes from word to word, and the picture grows along below. Mistakes are explained, mostly with a button that corrects them.
- **Links in PDFs:** hold Ctrl over a link to see where it leads.
- **Quotes from books** link back to the very passage, not only to the chapter.
- **Graphics card:** it now draws the graph, so thousands of notes move smoothly. Without one, everything works as before. If its driver crashes, the window comes back without it instead of staying empty.
- **`ppp search`** finds text in all documents of a folder, also in scans with `--ocr`. `ppp annotations` lists what you marked in books.

## Fixed

- What the find bar finds in a note is highlighted.
- Highlights in books and recent files stay when a file is renamed.

## Known limits

- The Windows version is new. If something looks or works differently from what you expect, please open an issue.
- On Windows, files can be copied from the app's list into the Explorer, but not dragged there.
- Saving rewrites the PDF, so a digital signature in it is no longer valid afterwards. Encrypted PDFs are read-only.
- On Fedora, pictures from phones (HEIC) also need `libheif-freeworld` from RPM Fusion.
- What differs from the macOS app is listed in [PARITY.md](https://github.com/M-Akram-H/PreviewPlusPlus-Rust/blob/fedora-v0.4.0/rust/PARITY.md).

The source code is under GPL-3.0-or-later. The licenses of the libraries inside are installed with the app.
