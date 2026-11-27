# Changes in this fork

This is a fork of [zigzag](https://github.com/simpsoka/zigzag) (Apache-2.0)
kept for EmbroIQ. Per section 4(b) of the Apache License 2.0, each file
changed here carries a "Modified for EmbroIQ" notice at its top, and every
change is listed below, newest last. Everything else is upstream's work,
unchanged.

## 2026-11-27: a machine-readable code on each design check

Based on upstream commit `61ab4aaf7ebbbdbd22d4a8482c8e79182693dda4`.

- `src/checks.rs`: a new public enum `checks::Code` (19 kinds) and a field
  `Issue::code`, set wherever an issue is made, so an app can offer a fix
  for an issue without reading its message. Messages, levels and the order
  of issues are unchanged. New test `each_issue_says_what_kind_it_is`.
- `src/studio/plan_keep.rs`: the studio's kept-plan file stores each
  issue's code (file version 2; a version 1 file is planned again). New
  test `each_check_kind_keeps_its_own_place`.

## 2026-11-27: a point budget for SVG import

- `src/svg.rs`: an import (`load_with_tree_and`, which `load` and
  `Document::from_svg` use) may flatten its paths and text into at most
  `MAX_IMPORT_POINTS` (4 million) points, and fails with "This SVG has too
  much detail" past that, instead of using gigabytes: a 160-byte SVG with a
  circle of radius 4e30 made 195 million points. `flatten_path` outside an
  import is unlimited, as before. New test
  `an_svg_whose_curves_make_too_many_points_is_refused`.
