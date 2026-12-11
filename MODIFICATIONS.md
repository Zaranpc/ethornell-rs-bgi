# Modifications in this fork

Base: `ethornell-rs` (MPL-2.0), upstream `xmoezzz/ethornell-rs`.
Maintained by this repository's fork owner (see the GitHub repository metadata).

The fork keeps the upstream engine architecture (host-driven `ethornell-app`, VM in
`ethornell-vm`, script parsing in `ethornell-script`) and adds Android support and
BGI 1.678 compatibility work.

## Android host (`ethornell-mobile`)

- C ABI `ethornell_android_*` used by a JNI bridge: init, create, step, input,
  pause, surface set/detach, event polling, diagnostics.
- Frame driving from the Java host (no internal window loop), audio backend through
  `oboe`/`cpal`, touch and keyboard input.
- Watchdog/diagnostics: current step phase, last native selector, engine log writer
  into a user-provided root.

## File system policy (`ethornell-app::file_policy`)

- Android storage is read-only for the game directory, so saves/config/diagnostics are
  redirected into a private user root (`bgi-user/` overlay) while resources stay
  read-only.
- Case-insensitive resolution with a per-session directory-name index; missing entries
  are answered without touching the filesystem, which keeps the thousands of
  save-slot probes on FUSE storage cheap.
- Mutation-aware invalidation (write/rename/delete/mkdir) and symlink-safe
  descriptor-relative lookups.

## BGI 1.678 compatibility

- Script function table: the table is opened as `RecordTableOpen(1832, 8)`; the port
  now learns the slot from `record_size == 8` instead of assuming the 1.622 address,
  and falls back to an engine-owned table.
- Script index for function descriptors is derived from registration order.
- `RecordTableFetch` falls back to same-shaped tables so cross-script function lookups
  keep working.
- `GraphConfigureSpriteDualBitmap` tolerates differently sized bitmaps (4:3 canvas vs
  16:9 window capture) and scales the secondary image instead of aborting the script.
- Scenario shadow interpreter can be driven from the VM's decoded `.bcs` loads
  (library scripts stay addressable so `resolve`/`call` can enter them).

## Notes

- Large third-party assets used for upstream desktop/web builds live under `images/`
  and `platform/`; they are kept to reproduce upstream behaviour.
- This fork does not include proprietary game data.
