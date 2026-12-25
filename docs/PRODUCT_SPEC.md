# Pawbit — product specification (1.0 direction)

## Product
Pawbit is an offline-first virtual companion for Windows and Android. It combines a gentle Tamagotchi loop, lightweight work-break tasks, collectible customization, and user-created content.

The primary value is emotional attachment: a small companion that lives alongside the user's workday. Productivity is supportive, never coercive.

## Decisions confirmed by the product owner
- Audience: workers.
- Role: hybrid companion + light productivity + collection + customization.
- Primary feeling: attachment.
- Rewards: optional tasks.
- Platforms: Windows and Android.
- Distribution: open.
- Active companions: one at a time.
- Creator: a completely separate Pawbit Creator application and Git repository; Pawbit only imports exported packs.
- Cloud: out of scope for now.
- Needs: gentle; no death, starvation, punishment, or pressure to check in.
- Sharing: local ZIP/file exchange only; no hosted marketplace in the first release.

## Core experience
1. The user opens Pawbit and is greeted by their selected companion.
2. The companion idles, reacts to taps, and has a small set of needs.
3. The user can pet, feed, play with, or let the companion rest.
4. Optional tasks reward the existing single click currency.
5. Clicks unlock cosmetics and room items.
6. All progress is saved locally. Users can export/import a backup.

## Companion rules
- One companion is active and visible at a time.
- Initial species: Puff and Tappy.
- Species identity is data-driven: display name, sprite sets, animation states, sounds, and interaction preferences.
- A species change replaces the active appearance; it does not spawn a second pet.
- Needs are soft signals. Fullness never falls below a safe floor; energy recovers while away.
- Missing days never causes death, lost items, or bond loss.
- Bond increases through positive interactions and is not reduced by inactivity.

## Needs and actions
- Fullness: restored by feeding; decreases slowly while away, with a floor.
- Energy: reduced slightly by play; restored by rest and offline recovery.
- Bond: long-term positive progress, never decays.
- Experience: earned through care and tasks; can support future milestones.
- Actions: pet, feed, play, rest.
- Mood is derived from current needs and bond; it is descriptive, not punitive.

## Productivity
- Optional daily/weekly tasks and short focus sessions.
- User-created tasks with title, cadence, and reward.
- No forced notifications, streak loss, or penalties for missed tasks.
- Rewards use the existing click balance; no second currency.

## Customization
- Species, skins, hats/accessories, room backgrounds, furniture, themes, animation packs, and sound packs.
- One active species and one equipped look at a time.
- Import/export packs as ZIP files.
- User packs are data-only; no executable scripts or arbitrary native code.
- Local sharing through files; no account or online catalog.

## Pack compatibility
- Pawbit imports validated ZIP packs created by external tools, including the independent Pawbit Creator project.
- Pawbit contains only the runtime pack reader and validator; it does not embed an editor, creator UI, or creator dependencies.
- The pack format is a documented interchange contract. The Creator implementation is maintained in a separate repository and released independently.
- PNG assets use transparent backgrounds and documented canvas/anchor dimensions.

## Local data and privacy
- No cloud account, remote database, analytics, or telemetry in the current scope.
- Each platform stores its own local save.
- Save format is versioned and backward-compatible.
- Users can export and import a portable backup file.
- A future cloud provider must sit behind a save-provider abstraction; game model must not depend on network availability.

## Non-goals for 1.0
- Multiplayer or pet visits.
- Cloud sync.
- Hosted marketplace or creator profiles.
- User scripts/mod execution.
- Multiple pets visible simultaneously.
- Competitive leaderboards, streak pressure, or punitive care mechanics.
