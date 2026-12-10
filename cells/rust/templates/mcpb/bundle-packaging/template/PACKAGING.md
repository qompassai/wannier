# Adopting this add-on

1. Copy `manifest.json` (rendered) to your server project's
   bundle root and adjust `server.entry_point`.
2. Lay the bundle out as: `manifest.json`, `server/` (the
   built server), optional `icon.png`, optional `assets/`.
3. Validate the manifest and record the bundle digest with
   this crate (`validate_manifest`, `bundle_digest`) before
   packing the zip.
4. Secrets are `user_config` prompts — never values in the
   bundle.
