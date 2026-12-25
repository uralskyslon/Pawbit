# Pawbit Creator / SDK — format direction

## Goals
Support non-technical creators and advanced pack authors. A user should be able to create a skin or companion from images without writing code.

## Two tools, one format

### In-app Creator
- Pick a species/base template.
- Import transparent PNG images.
- Recolor supported layers.
- Add accessories and backgrounds.
- Preview idle, happy, play, sleep, and interaction states.
- Export a validated ZIP pack.

### Standalone Pawbit Creator
- PNG and sprite-sheet import.
- Crop/grid detection with manual frame selection.
- Animation timeline, frame duration, loop preview, and anchor editing.
- Layer ordering and palette tools.
- Manifest editor, compatibility validation, and ZIP export.

## Planned pack layout

    my-companion-pack/
    ├── manifest.json
    ├── preview.png
    ├── companion/
    │   ├── companion.json
    │   └── sprites/
    │       ├── idle.png
    │       ├── happy.png
    │       ├── play.png
    │       └── sleep.png
    ├── accessories/
    ├── backgrounds/
    └── sounds/

## Manifest direction
A manifest should declare:
- format version and unique pack ID;
- name, author, description, license, and preview image;
- minimum Pawbit runtime version;
- species ID and display metadata;
- canvas dimensions, anchor point, and frame definitions;
- animation IDs, frame order, duration, and loop mode;
- optional accessory slots and background assets.

## PNG rules (initial target)
- RGBA PNG with transparent background.
- Fixed canvas size per species; initial runtime target should use the existing 144×112 logical sprite canvas unless art review chooses a new shared size.
- Frame dimensions and animation counts are explicit in the manifest.
- Reasonable per-image and per-pack size limits.
- Reject malformed images, unsupported color formats, path traversal, duplicate IDs, and missing references.
- PNG decoding must happen in the shared runtime validator so Windows and Android accept the same assets.

## Compatibility and security
- Packs contain data only: images, audio, JSON, and optional localization strings.
- No JavaScript, Lua, Rust dynamic libraries, shell scripts, or executable code.
- Reject absolute paths and .. path components.
- Validate all referenced assets before making a pack selectable.
- Keep the current pack.txt format supported while the v2 manifest is introduced.

## Current implementation status
The existing SDK already supports text-defined skins, themes, hats, and a constrained 36×28 pixel-art sprite format with one or eight frames. PNG import, visual editing, animation timeline, and ZIP export are future implementation work; this document defines the intended format direction, not existing functionality.
