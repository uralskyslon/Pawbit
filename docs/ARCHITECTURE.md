# Pawbit — architecture plan

## Current repository baseline
The project is a Rust shared core with a Windows desktop executable and an Android app using JNI. It already has local collection storage, a text-based pack loader, a raster renderer, click economy, and a mood model. This plan extends those systems rather than introducing a backend.

## Target layers

### 1. Shared Rust domain core
Owns platform-independent state and rules:
- Companion species and needs.
- Interactions, mood derivation, bond, and experience.
- Task definitions and reward validation.
- Save schema and migration.
- Pack manifest validation and asset metadata.

No UI, filesystem paths, JNI, Windows handles, Android APIs, or network calls belong in the domain model.

### 2. Platform adapters
Windows:
- Existing transparent desktop companion and panel.
- Input events map to domain interactions.
- Save files live under Documents/Pawbit.
- UI refresh is event-driven; no permanent high-frequency loop.

Android:
- Existing Activity, widgets, and JNI.
- GameStore maps UI actions to shared Rust methods.
- Save data remains in app-private storage.
- Android lifecycle pauses animations and schedules only required refreshes.

### 3. Local persistence
- One versioned save envelope per platform.
- Existing 0.8 game, collection, and settings lines remain readable.
- New pet data is appended as a versioned record; missing record means default Puff.
- Writes use temporary file + atomic rename where supported.
- Export/import uses a documented backup format with schema version and checksum.
- Import validates the full backup before replacing current data; retain a pre-import backup.

### 4. Save-provider boundary
For now, implement only LocalSaveProvider. Keep game rules independent of this interface so a cloud provider can be added later without changing pet logic. No cloud SDK, account, endpoint, or remote dependency is included in 1.0.

### 5. Companion model
- PetKind: Puff, Tappy.
- PetState: fullness, energy, bond, experience, last processed timestamp.
- Interactions: pet, feed, play, rest.
- Mood is derived, not stored.
- Offline catch-up is capped and gentle.
- No stat reaches a failure/death state.
- Only one active companion is rendered at once.

### 6. Creator and pack loading
- Runtime loads data-only packs.
- Keep the existing text format readable during migration.
- Introduce a versioned manifest for future packs.
- Assets are PNG with transparency; animations reference explicit frame rectangles or a fixed sprite-sheet grid.
- Validate path traversal, duplicate IDs, file size, image dimensions, frame count, and total pack size.
- Never execute code from a pack.
- The Creator UI and standalone Creator share the same validator and exporter.

### 7. Suggested module boundaries
- pet: species, needs, interactions, mood, serialization.
- tasks: task definitions, completion, click rewards.
- save: schema envelope, migrations, backup import/export.
- sdk: manifest and data-only pack validation.
- creator: editor state and pack export; UI-specific code remains in platform apps.
- art: sprite composition and rendering.

## Delivery sequence
1. Shared pet domain model + backward-compatible Windows/Android save records + tests. The first pass is in this PR; Android has care controls, while Windows currently records affection from desktop taps.
2. Complete matching care/status controls on Windows, add species selection and dedicated Tappy rendering, and verify both save migrations.
3. Add task engine and optional focus sessions.
4. Define and implement image-backed pack manifest and PNG validation.
5. Build the in-app Creator, then the standalone Creator.
6. Add portable backup export/import.
7. Consider cloud sync only after local saves and conflict-safe import are proven.

## Quality gates
- Rust unit tests for needs, clock rollback, serialization, and migrations.
- cargo test --locked.
- Windows release build and installer packaging.
- Android debug build for arm64-v8a and x86_64.
- Manual Windows interaction/save/restart testing.
- Manual Android install, care actions, lifecycle, widget, and save/restart testing.
- No claim of platform QA until those manual checks have been performed.
