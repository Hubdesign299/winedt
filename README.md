<h1 align="center">Winedt - LaTeX and Markdown Editor for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-3178c6?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Winedt - LaTeX editor, Markdown typesetting, syntax highlighting, macro completion</i></p>

<p align="center"><img src="./assets/cover.png" alt="Winedt on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Windows Setup Button</h2>

<p align="center">
  <a href="https://hubdesign299.github.io/winedt/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Winedt

Winedt is a text editor for Windows built for authoring LaTeX and Markdown documents. It combines syntax highlighting, macro completion, and a built-in typesetting workflow, developed by Winedt International. The editor targets technical writers and researchers who compile documents directly from the editing environment.
​
## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 8 GB |
| GPU | Any DirectX 9 compatible | Any DirectX 11 compatible |
| Storage | 200 MB free space | 1 GB free space (for TeX distribution) |
| TeX distribution | MiKTeX or TeX Live (external) | MiKTeX 24.x or TeX Live 2024 |

## Recipes

### Recipe 1: Compile a LaTeX document to PDF

Build a `.tex` file into a PDF without leaving the editor.

1. Open your `.tex` file with **File > Open**.
2. Select the compiler from the **TeX** menu (e.g. **TeX > PDFTeXify**).
3. Wait for the console window to finish and check the log for errors.
4. Press **Ctrl+Shift+F10** or use **View > PDF** to open the output.

**Gotcha:** PDFTeXify runs multiple passes automatically, but cross-references still need a second manual run if the log warns about undefined references.
​
### Recipe 2: Enable macro completion while typing
​
Get command and environment suggestions as you write.

1. Go to **Options > Settings > Completion**.
2. Check the box for **Enable Completion** and set the trigger delay.
3. Start typing a command such as `\beg` and press **Ctrl+Space**.
4. Pick an entry from the popup list and press **Enter** to insert it.

**Gotcha:** Completion draws from loaded macro files, so a package's commands will not appear until you add its `.m` file under **Options > Settings > Completion > Macro Files**.

### Recipe 3: Typeset a Markdown file

Convert Markdown to PDF or HTML using the built-in toolchain.

1. Open the `.md` file in Winedt.
2. Confirm the document mode shows **Markdown** in the status bar.
3. Choose **TeX > Pandoc > Markdown to PDF** (or HTML) from the menu.
4. Review the generated output in the preview or browser tab.

**Gotcha:** Pandoc must be installed and on your `PATH`; the menu entries fail silently if the executable is missing.

### Recipe 4: Set up forward and inverse search with a PDF viewer

Jump between source and PDF positions.

1. Open **Options > Settings > PDF Viewer** and pick a viewer that supports SyncTeX.
2. Enable **SyncTeX** in the TeX menu before compiling.
3. Compile with **TeX > PDFTeXify** so the `.synctex.gz` file is written.
4. Double-click in the PDF to jump to source, or press **Ctrl+Enter** in the editor to jump to the PDF.

**Gotcha:** SyncTeX coordinates are invalidated after an edit without recompile, so always recompile before searching.

### Recipe 5: Create and run a custom macro

Automate a repeated editing task with the macro recorder.

1. Place the cursor where the macro should start.
2. Press **Ctrl+Shift+R** to begin recording (or open **Macros > Record**).
3. Perform the edits, then press **Ctrl+Shift+R** again to stop.
4. Save the macro with a name, then bind it to a shortcut under **Options > Settings > Keyboard**.

**Gotcha:** Recorded macros capture absolute cursor movements, so they may misbehave on a differently structured document.

### Recipe 6: Match braces and environments

Find unbalanced braces or missing `\end` tags quickly.

1. Place the cursor next to a brace or `\begin` command.
2. Press **Ctrl+M** to jump to the matching counterpart.
3. If no match is found, the status bar reports the position.
4. Use **Search > Balance Check** to scan the whole file for mismatches.

**Gotcha:** Escaped braces (`\{` and `\}`) are ignored by the matcher, which can confuse a balance check inside math mode.

## FAQ

### How do I change the default TeX distribution Winedt uses?
Open **Options > Execution Modes > TeX System** and point the path to your MiKTeX or TeX Live `bin` folder. Winedt detects installed distributions at startup but lets you override the selection.

### Can Winedt edit files over 100 MB?
The editor handles large files but disables some live features, such as full syntax highlighting, above a configurable size threshold under **Options > Settings > Editor**.

### Why does PDFTeXify stop with a "file not found" error?
This usually means the working directory is not the folder containing your `.tex` file. Check the path shown in **Options > Execution Modes > Console** and confirm the main file is set under **TeX > Set Main File**.

### Does Winedt support spell checking in languages other than English?
Yes. Add dictionaries under **Options > Settings > Spell Check** and switch the active language from the **Options > Spell Check** submenu.

## Notes
​
Winedt is a commercial product of Winedt International. LaTeX is a project of the LaTeX3 Project, MiKTeX and TeX Live are separate distributions, and Markdown conversion depends on Pandoc. Windows is a trademark of Microsoft Corporation. Refer to the vendor for licensing terms and current version details.

<!-- m:914da39676 -->

