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

## 2026-11-28: file repair keeps stops in the same thread

- `src/formats/repair.rs`: a machine file's blocks that sew the same thread
  one after another are no longer joined. They're the machine's stops
  (appliqué's place-the-fabric and trim steps, or a pause), and joining them
  made the fixed copy sew an appliqué's tack-down and cover without
  stopping. `Checked` gains `stops`, how many there are; the "join" fix is
  gone. The other fixes are unchanged. The test
  `the_safe_fixes_are_made_and_said` now expects the stop kept; new test
  `applique_stops_survive_the_check_in_every_format`.

## 2026-11-28: lettering keeps the typed text when a letter case is applied

- `src/document/lettering.rs`: when a lettering object's case isn't As
  typed, its settings also hold `typed=`, the text as typed
  (percent-encoded). Reading it back, the typed text is the object's text
  if setting it in the object's case gives the text the element holds;
  otherwise the element's text wins, as before. As typed writes nothing new.
  The test `lines_alignment_scale_and_case_round_trip` now expects the
  typed text back.
- `src/document/glyphs.rs`: glyph boxes and carets are matched against the
  text as set (case applied). New test
  `glyphs_follow_the_text_as_set_in_its_case`.
