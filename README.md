<h1 align="center">Readcube Papers - Reference Manager and PDF Library for Windows 10/11</h1>

<p align="center"><i>Readcube Papers organizes PDFs and citations into searchable libraries, supports in-document annotation, and inserts formatted references into Word and Google Docs. This page documents requirements, configuration paths, shortcuts, CLI flags, and known fixes for researchers and IT admins deploying on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Readcube Papers on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://weirussell.github.io/readcube-papers/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#sync-method-comparison">Sync Method Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Readcube Papers is a desktop reference manager that pairs a local PDF library with a cloud-synced citation store, so the same metadata and annotations are reachable from the Windows app, the browser extension, and the Word/Google Docs add-ins.

### What It Does

It imports PDFs by drag-and-drop, DOI lookup, or folder watch, extracts embedded metadata, and stores highlights, sticky notes, and freehand ink in a sidecar annotation layer rather than flattening them into the PDF. Citation insertion happens through a connector that talks to the desktop app over a local loopback port.

### Who It Is For

Graduate students, lab groups, and research-ops teams that maintain libraries in the thousands of references and need consistent citation formatting across Word and Google Docs. Admins care about the per-machine cache footprint and the loopback requirement for the citation connector.

### What Ships in the Build

The installer delivers the main `Papers.exe` app, the `papers-cli.exe` helper for scripted import/export, the Word add-in registration, and a background sync service. No separate license server is needed for personal libraries; institutional SSO is configured inside the app.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1909 (build 18363) | Windows 11 22H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.8 GHz or better |
| RAM | 4 GB | 8 GB (16 GB for libraries over 10,000 refs) |
| Display | 1280 x 800 | 1920 x 1080, 125% scaling tested |
| Storage | 2 GB free plus library size | SSD with 20 GB free for annotation cache |
| Library size | Up to 2,000 references | 10,000+ references with indexed full text |

## Key Features

* **Searchable library index** , extracts full text from imported PDFs and indexes title, author, abstract, and body for instant query.
* **Annotation layer** , stores highlights, notes, and ink separately from the source PDF so the original file stays unmodified.
* **Citation connector** , inserts formatted references into Word and Google Docs via a local loopback bridge.
* **Metadata lookup** , resolves DOI, PMID, and arXiv identifiers against online catalogs and merges fetched fields.
* **Smart collections** , builds saved queries that auto-update as new references match the rule set.
* **Bulk import** , ingests folders of PDFs and matches each file to existing or new metadata records.
* **Duplicate merge** , detects records sharing a DOI or normalized title and offers field-level merge.
* **Export to BibTeX and RIS** , writes citation libraries in formats accepted by LaTeX and other managers.

## Configuration

| Path | Purpose |
|------|---------|
| `%APPDATA%\Readcube\Papers\settings.json` | Per-user application settings and UI state |
| `%LOCALAPPDATA%\Readcube\Papers\Cache` | Thumbnails, full-text index, and render cache |
| `%LOCALAPPDATA%\Readcube\Papers\Logs` | Rotating diagnostic logs, one file per session |
| `%APPDATA%\Readcube\Papers\Libraries` | Local library database and metadata store |
| `%PROGRAMDATA%\Readcube\Papers\connector.json` | Machine-wide citation connector port and registration |
| `%USERPROFILE%\Documents\Papers Library` | Default attachment root for imported PDFs |

| Setting | Default | Notes |
|---------|---------|-------|
| Connector port | 39421 | Loopback port used by Word and browser add-ins |
| Auto-start on login | Enabled | Toggle in Settings, General |
| Update channel | Stable | Switch to Beta for pre-release builds |
| Log level | Info | Set to Debug for connector diagnosis |
| Telemetry | Enabled | Opt out sends only crash reports |
| Full-text index depth | Title and abstract | Raise to Full text for body search |
| Attachment root | Documents\Papers Library | Change before large imports to avoid re-linking |

## Sync Method Comparison

| Method | Sync scope | Typical latency | Library size ceiling | When to pick |
|--------|-----------|-----------------|----------------------|--------------|
| Cloud sync | Metadata, annotations, PDFs | 2 to 10 s per item | 50,000 refs | Multi-device users with steady connectivity |
| Local only | This machine | None | Disk-bound | Offline labs, air-gapped workstations |
| WebDAV mirror | Attachments only | 1 to 5 min per batch | Disk-bound | Institutional storage with own backup policy |
| Manual export | BibTeX, RIS, PDF bundle | Manual | Unlimited | Archival snapshots and handoff to collaborators |

Cloud sync batches annotation deltas aggressively; WebDAV mirror is attachment-only and does not carry annotation state, so pair it with cloud sync for metadata.

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open search bar | Ctrl+F |
| New note on selection | Ctrl+Shift+N |
| Highlight selected text | Ctrl+Shift+H |
| Toggle left library pane | Ctrl+1 |
| Toggle right metadata pane | Ctrl+2 |
| Insert citation in Word | Alt+Shift+P |
| Open preferences | Ctrl+, |
| Import PDF from clipboard path | Ctrl+Shift+I |
| Copy formatted citation | Ctrl+Shift+C |
| Toggle full-screen reading | F11 |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--import` | `path` | Import a PDF or folder into the active library |
| `--export` | `bibtex\|ris` | Export the library to the given format |
| `--library` | `name` | Target a specific library instead of the default |
| `--lookup` | `doi` | Resolve a DOI and add the resulting record |
| `--reindex` | none | Rebuild the full-text search index |
| `--connector-status` | none | Print the loopback connector state and port |
| `--log-level` | `debug\|info\|warn` | Override the configured log level for one run |
| `--clean-cache` | none | Remove thumbnail and render cache files |

```
papers-cli.exe --library "Thesis" --import "D:\papers\2024" --log-level debug
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Success |
| 1 | Import or file read error |
| 2 | Invalid argument or unknown library |
| 3 | Connector port unavailable |
| 4 | Metadata lookup failed (no matching record) |

## Troubleshooting

### Citation insert fails in Word with connector error

The add-in cannot reach the desktop app on the loopback port, usually because the app is closed or the port is blocked.

1. Confirm `Papers.exe` is running in the system tray, not only the background service.
2. Run `papers-cli.exe --connector-status` and note the reported port.
3. Check that no firewall rule blocks loopback on that port.
4. Restart Word after the app is confirmed reachable.
5. If the port differs from `connector.json`, edit it and restart the connector service.

### Full-text search returns nothing for imported PDFs

PDFs imported while the index was set to title-and-abstract will not match body queries.

1. Raise Full-text index depth to Full text in Settings.
2. Run `papers-cli.exe --reindex` and wait for completion.
3. Verify the Cache directory has write permission for your user.
4. Re-run a body-term query to confirm results appear.

### Annotations missing after moving the attachment root

Changing the attachment folder without re-linking orphans annotation records tied to old file paths.

1. Revert the attachment root to the previous path.
2. Move files back, or use the re-link dialog to repoint each file.
3. Confirm highlights reappear before changing the root again.
4. Apply the new root only after the library reports zero orphaned records.

### High memory use with a large library open

Libraries above 10,000 references with full-text indexing can exceed 4 GB working set.

1. Lower Full-text index depth back to title and abstract.
2. Run `papers-cli.exe --clean-cache`.
3. Close unused libraries via the library switcher.
4. Increase RAM or split the library into topical sub-libraries.

## FAQ

### Does the citation connector need internet access?

No. The Word and Google Docs add-ins talk to `Papers.exe` over a loopback port. Internet is only required for metadata lookups and cloud sync.

### Can two Windows accounts share one library?

A library lives under the user profile, so each Windows account gets its own copy. Use cloud sync with a shared institutional group to keep a common library across accounts.

### What happens to my annotations if I open a PDF in another reader?

Annotations are stored in the library database and the render cache, not embedded in the PDF by default. External readers will not show them unless you export a flattened copy.

## Notes

Readcube Papers is a product of ReadCube, now part of Clarivate. Windows, Word, and Google Docs are trademarks of their respective owners. Behavior described here reflects the current stable build and may differ in beta channel releases.