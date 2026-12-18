# Tiger Style CMake — Sources

Detail file for `TIGER_STYLE_CMAKE.md`. Open when verifying a version claim or citation [C1]–[C9].

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-14; use documentation matching your
pinned version):

- **[C1]** [CMake 4.4.4 release announcement (Kitware)](https://www.kitware.com/cmake-4-4-4-available-for-download/) — current release, 8 October 2026; downloads at [cmake.org/download](https://cmake.org/download/).
- **[C2]** [CMake 4.0 release notes](https://cmake.org/cmake/help/latest/release/4.0.html) — compatibility with versions older than 3.5 removed; `<min>...<max>` policy range form.
- **[C3]** [CMake 3.23 release notes](https://cmake.org/cmake/help/latest/release/3.23.html) — `target_sources`/`install` file sets, `CMAKE_LINK_LIBRARIES_ONLY_TARGETS`.
- **[C4]** [cmake-presets(7) manual](https://manpages.debian.org/unstable/cmake-data/cmake-presets.7.en.html) — schema versions 1–10 mapped to CMake releases (6 ↔ 3.25, 8 ↔ 3.28, 10 ↔ 3.31), workflow presets.
- **[C5]** [CMake debugger merge request (Kitware GitLab)](https://gitlab.kitware.com/cmake/cmake/-/merge_requests/8338) and [Microsoft's debugger notes](http://devblogs.microsoft.com/visualstudio/debug-cmake-scripts-on-linux-with-visual-studio/) — `--debugger`/`--debugger-pipe`, DAP, CMake 3.27+.
- **[C6]** [neocmakelsp (GitHub)](https://github.com/neocmakelsp/neocmakelsp) — version 0.11.0 (July 2026) per the crate listing at [lib.rs](http://lib.rs/crates/neocmakelsp); docs at [neocmakelsp.github.io/docs](https://neocmakelsp.github.io/docs).
- **[C7]** [cmake-language-server (GitHub)](https://github.com/regen100/cmake-language-server) — latest tag v0.1.11.
- **[C8]** [cmakelang release notes](https://cmake-format.readthedocs.io/en/latest/release_notes.html) and [PyPI download statistics](https://pypistats.org/packages/cmakelang) — cmake-format's project; latest release 0.6.13. Project home: [cheshirekow/cmake_format](https://github.com/cheshirekow/cmake_format).
- **[C9]** [CMake 4.4 release notes](https://cmake.org/cmake/help/latest/release/4.4.html) — the `discover_tests()` command (test-time discovery by CTest from a user-provided discovery command, with test names, arguments, and properties from regular-expression captures) and the Ninja `test_prep/<test-name>` targets under `CMAKE_TEST_BUILD_DEPENDS`.

Where a version is cited for a feature, the citation is the release record
above or the command's own documentation for the pinned version.
