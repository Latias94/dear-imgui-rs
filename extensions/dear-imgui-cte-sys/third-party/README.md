# Third-party sources

The crate packages the following pinned upstream sources:

- `cimCTE`: https://github.com/cimgui/cimCTE at
  `c0292b2159b1c7967de0128c32d88fe0c34b7710`. This revision does not contain a
  standalone license file; its README and source notices are retained verbatim.
- `ImGuiColorTextEdit`: https://github.com/goossens/ImGuiColorTextEdit at the
  `cimCTE` gitlink revision `17981ba721317e27b84f5c0e1db7b9c53a1cdb55`.
  Its license is retained at `cimCTE/ImGuiColorTextEdit/LICENSE`.

The revisions are also recorded in `../Cargo.toml` so packaged crates retain
the source identity without Git metadata.
