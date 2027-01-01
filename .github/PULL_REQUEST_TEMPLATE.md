## Summary

What changed and why? Which platform(s) does it affect?

## Related issues

Closes #

## Checklist

- [ ] Windows files in `windows/` (`MacroMasterHUD.ps1`, `.exe`, `.ico`, launchers, `SHA256SUMS.txt`) untouched or updated consistently.
- [ ] Macro JSON and settings remain compatible with existing saved files.
- [ ] Linux checks pass: `cd linux && cargo test --workspace --locked && cargo build --locked`.
- [ ] Windows behavior verified manually if Windows code or UI changed.
- [ ] Documentation updated where behavior or setup changed.
- [ ] No secrets, personal config, or generated binaries committed.
- [ ] Targets `dev` (or `main` for documentation-only fixes).

## Testing notes

Steps and results, including platform/session type (Windows version; Linux Wayland/X11 and active `IN:`/`OUT:` backends).
