# Claude Pro accounts rechecked (2026-11-27)

## Claude Pro 1 — mattecase1234
- State: ended; `subscription_status=canceled`, `organization_type=claude_free`, `billing_type=none`.
- Usage call: HTTP 403 (`oauth_not_allowed_for_organization`); the account-ending status above independently meets the removal rule.
- Change: removed `Claude Pro 1` from the Seamless Taskbar AI tile. Every `ai.auth_*` value was left untouched; `anthropic` remains in `detectedProviders`.
- Setting length: 2553 characters before, 2273 characters after.
- Backup: `H:\Windhawk Configuration\backups\2026-11-27-claude-pro-removal\ai.settings_v1.bak-20261127-100244-Claude-Pro-1.json`
- Rollback: restore `ai.settings_v1` from that backup and restore `ai.settings_v1_len` to 2553.

## Claude Pro 2 — bestjake825
- State: active and paid; `subscription_status=active`, `organization_type=claude_pro`, `billing_type=stripe_subscription`.
- Change: none; it remains in the tile.

The removed account will disappear from the tile at the next taskbar mod load.
