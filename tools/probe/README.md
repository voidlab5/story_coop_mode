# revived-probe (Agent A, A65)
A throwaway, read-only probe DLL for larp's `mods\` loader: it logs how larp loads mods and maps the title, the
hook sites as bytes, and a few game reads. **No hooks, no writes.** Details in `src/lib.rs` and
`docs/findings/a65-larp-deep-dive.md`. Replaced by the real client core (B92).

Build (Linux, MinGW):
```
rustup target add x86_64-pc-windows-gnu    # once; plus the gcc-mingw-w64-x86-64 package
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc cargo build --release --target x86_64-pc-windows-gnu
```
On the PC it goes in `Larp\mods\` under a versioned name (`revived-probe-0.0.1.dll`), checked by SHA-256.
It writes `Larp\logs\revived-probe-<unix time>.log`; `REVIVED_PROBE_SECONDS` (default 900) is how long it reads.
