# FileDjinn - Local File Deduplication & Merge Tool

A desktop application for consolidating files from multiple folders into one primary library, ensuring no duplicate files are copied based on content hashing.

## Features

- **Content-based deduplication** using BLAKE3 hashing
- **Recursive folder scanning** with no depth limits
- **Two filtering modes**: Known file types or all files
- **Preview before copy** - review all planned actions
- **Safe operation** - no deletions, no overwrites
- **Audit logging** - export to CSV or JSON

## Supported File Types

### Photos
jpg, jpeg, png, heic, tif, tiff, webp, bmp

### RAW Photos
cr2, cr3, nef, arw, orf, rw2, dng, pef, srw, raf

### Videos
mp4, mov, avi, mkv, mts, m2ts, wmv

### Documents
txt, md, rtf, pdf, doc, docx, xls, xlsx, ppt, pptx, csv, odt, ods, odp

### Code
py, js, ts, java, c, cpp, h, cs, go, rs, html, css, json, xml, yaml, yml, sql, sh, ps1, ini, cfg, toml

## Prerequisites

- [Node.js](https://nodejs.org/) (v18 or later)
- [Rust](https://rustup.rs/) (latest stable)
- Windows: Visual Studio Build Tools with C++ workload

## Development Setup

1. Install dependencies:
```bash
npm install
```

2. Run in development mode:
```bash
npm run tauri dev
```

3. Build for production:
```bash
npm run tauri build
```

## Project Structure

```
FileDjinn/
├── src/                    # React frontend
│   ├── components/         # UI components
│   ├── stores/             # Zustand state management
│   └── styles/             # CSS styles
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── core/           # File scanning, hashing, copying
│   │   ├── db/             # SQLite database operations
│   │   ├── models/         # Data structures
│   │   ├── config/         # Settings management
│   │   └── commands/       # Tauri IPC handlers
│   └── Cargo.toml
├── package.json
└── tauri.conf.json
```

## How It Works

1. **Select Primary Library** - Your main folder where all unique files will be organized
2. **Add Source Folders** - Folders to scan for files
3. **Choose Filter Mode** - Known file types or all files
4. **Start Scan** - Recursively scan and hash all files
5. **Review Results** - See which files are new vs duplicates
6. **Execute Copy** - Copy only approved new files

## Destination Organization

Files are automatically organized by date:

- **Photos/Videos**: `Primary/Photos/YYYY/YYYY-MM-DD/` or `Primary/Videos/YYYY/YYYY-MM-DD/`
- **Documents/Code**: `Primary/Documents/YYYY/` or `Primary/Code/YYYY/`
- **Other**: `Primary/OtherFiles/YYYY/`

## License

MIT
