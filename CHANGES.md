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

## 2026-11-28: a placed machine file is sewn as digitized

- `src/design.rs`, `src/formats/mod.rs`: `Design` gains `as_digitized`,
  the input shapes whose stitches are written as they were digitized (a
  machine file placed into a design: its pieces already have the
  digitizer's tie-ins and tie-offs). The caller sets it after planning;
  empty, nothing changes. For a run that begins with such a shape and
  already starts with a tie, the writer adds no tie-in; for one that ends
  with such a shape and already ends with a tie, no tie-off (before a cut,
  a change of thread or the end). Every other run, and a placed piece
  without ties of its own, is tied as before. A tie is told as
  `repair` tells one (`repair::tied`, now `pub(crate)` with `ENDS`), in
  the points written, so a tie the shortest stitch leaves out is no tie.
  Before this, exporting a design with a placed file tied each of its
  pieces twice at both ends. `src/studio/plan_keep.rs` fills the new
  field (empty). New tests `a_run_sewn_as_digitized_gets_a_tie_only_where_it_has_none`,
  `a_shape_not_sewn_as_digitized_is_tied_even_if_it_looks_tied`,
  `a_tie_off_is_left_out_before_a_cut_a_change_of_thread_and_the_end`,
  `a_tie_too_short_to_be_written_is_no_tie` and
  `a_placed_file_sewn_as_digitized_keeps_its_ties_and_gains_none`.
- `src/design.rs`: shortening travel leaves objects sewn as drawn
  (`Kind::Manual`) where they are, as it does an object with a start or
  end point. Their stitches, and so the order of them, are exactly as
  someone digitized them; a placed machine file's pieces in one thread
  were sewn in another order (`[0, 2, 4, 3, 1]` for five far apart).
  New test `a_placed_file_sews_in_its_own_order` (also with 320 pieces).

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

## 2026-11-28: trim and stop can be turned off under a group, and PES and JEF keep a cut with no move

- `src/svg.rs`: `Shape::trim_setting` and `Shape::stop_setting`, as
  `trim_before_setting`: off is kept only where a group turns the setting
  on. The three share `flag_setting` and `inherited_stroke_flag`.
- `src/params.rs`: `tokens` writes trim and stop set off as `trim=0` and
  `stop=0`, which `parse` already read.
- `src/document/mod.rs`: saving an object passes its trim and stop through
  those, as it does trim before, so a file without such groups saves byte for
  byte as before; a stroke-only element writes them with `stroke.` where a
  group sets its stroke's.
- `src/formats/pes.rs`: a cut that stitches follow with no move between (two
  objects that touch, cut after the first) is written as a move of nothing
  flagged as a cut. It was left out, so the machine sewed on.
- `src/formats/more.rs`: in JEF the same cut is three jumps of nothing
  (pyembroidery's command trim, which `read_jef` reads as a cut), counted in
  the header.
- New tests `trim_and_stop_turned_off_are_written_and_read_back`,
  `trim_and_stop_can_override_a_group_and_roundtrip`,
  `a_stop_from_a_group_turned_off_is_not_sewn`,
  `a_cut_with_no_move_is_kept_in_every_format`,
  `a_cut_before_a_move_writes_nothing_more` and
  `a_jef_header_counts_a_cut_with_no_move`.

## 2026-11-28: VP3 cuts are read as cuts, and every design in a VP3

- `src/formats/read.rs`: in a VP3, the cut (`80 03`, which `write_vp3`
  and pyembroidery write) is read as a cut, and the record after it, short
  or long, as the move to where sewing goes on and the stitch it lands
  with, as a jump and the stitch after it are read in PES, DST and JEF. A
  thread block's first record is read the same way: no thread runs to
  where a thread starts. VP3 has no jump: writers
  fold the travel after a cut into the next record. Before, the cut only
  began a new run, unmarked, and the move was read as a stitch when it was
  under 25.5 mm: a VP3 with a cut and a 20 mm move read back as one run with
  a 20 mm stitch across, so opening it as a design, placing it into one or
  checking it sewed that stitch. A long record with no cut before it is
  still a stitch. `a_cut_with_no_move_is_kept_in_every_format` now covers
  VP3 too; new tests
  `a_vp3_cut_is_read_as_a_cut_and_the_move_after_it_as_travel` and
  `a_long_vp3_stitch_with_no_cut_before_it_is_still_a_stitch` and
  `a_vp3_reads_back_point_for_point_as_the_formats_with_jumps`: a VP3 that
  `write_vp3` wrote reads back with the same runs, point for point, as
  the PES, DST and JEF of the same design, cuts with no move included.
- `src/formats/read.rs`: a VP3 may hold several designs one after another
  (`00 03 00` and a length, each with its own center and thread blocks);
  every one is read now, not only the first. A file saved by a Pfaff
  machine held three, one thread each, and read as the first alone: 65 of
  its 141 stitches. One cut short keeps the designs before it and says the
  file was cut short. New test `a_vp3_of_several_designs_reads_every_one`.

## 2026-11-28: an appliqué's cover keeps its corner stitches under 7 mm

- `src/stitch/satin.rs`: `rails_from_centerline_within(line, closed, width,
  longest)`, rails along a centerline whose corners' mitre (up to twice the
  half width, `MAX_MITRE`) is cut short so the stitch across a corner is at
  most `longest`, never narrower than `width`. `rails_from_centerline` is
  unchanged (it calls the same code with the full mitre).
- `src/design.rs`: `applique_runs` builds the cover's rails with it, at the
  satin split length (`defaults::SATIN_SPLIT`, 7 mm) less twice the cover's
  pull compensation. The cover is never split, so before this a sharp
  corner sewed stitches about twice the cover width: 12.2 mm on a 6 mm cover
  at a star's point, 8.2 mm at 4 mm. Round outlines are unchanged; the
  placement line and tack-down are unchanged. New tests
  `an_applique_covers_stitches_stay_under_the_split_length_at_sharp_corners`,
  `a_shortened_corner_still_covers_the_fabrics_edge` and
  `a_rounded_applique_cover_is_as_before`.

## 2026-11-28: an app can use only its own fonts

- `src/svg.rs`: `own_fonts_only(Some(family))` stops the font list from
  reading the system's fonts: lettering and SVG text then use only the
  fonts that come with ZigZag and the files the app names (`use_fonts`,
  `add_fonts`, kept through a re-read). Text in a family that isn't there,
  and in serif, sans-serif and the other generic families, is set in
  `family`. `None` (the default) reads the system's fonts as before. Called
  after fonts were read, the list is read again. New `stand_in_font`.
- `src/document/lettering.rs`: `default_font` is that family when one was
  named.
- `tests/own_fonts.rs` (new, its own process, since the font list is one
  per process): only the shipped families are listed, the default is the
  stand-in, named files survive a re-read, and text in a missing family,
  sans-serif, serif or an installed system font sets as the stand-in.

## 2026-11-29: an SVG's pictures are never loaded

- `src/svg.rs`: the options every import reads an SVG with (`parse_tree`,
  `load_with_tree_and`, and so `load`, `Document::from_svg` and
  `Document::add_svg`) give usvg an `image_href_resolver` that loads
  nothing, so usvg leaves out every `<image>` and `feImage`. Before this, an
  `href` naming a local file was read whole (`/dev/zero` until memory ran
  out), and a gzipped SVG inside a `data:` URL was unpacked with no limit
  (8.6 MB of SVG became 1 GB). Pictures were never sewn, so stitches are
  unchanged. A whole `.svgz` file passed to `parse_tree` is still unpacked
  as before.
- `tests/svg_images.rs` (new): a local PNG or SVG an image names, `/dev/zero`,
  and a PNG, an SVG and a gzipped SVG inside `data:` URLs are not loaded,
  and the rest of the file still opens and can be added to a design.

## 2026-11-29: an object can be come to with a jump and no cut

- `src/params.rs`: `Params::jump_before` (`jumpbefore`, `jumpbefore=0`):
  come to this object with a jump and no cut, as a machine file moves
  between its own runs. Read, written back, inherited from a group like
  `trim_before`. New test `jump_before_reads_and_writes_back`.
- `src/design.rs`: such an object starts a run of its own with no cut
  (`Run::trim_before` false), however near or far: it's never sewn across
  (a short gap, Connect Gaps, a hand-drawn way, under its own satin) and
  never cut, unless a cut is asked for (its `trim_before`, or `trim` on the
  object before), which still wins. Joined satins, shortening travel and
  the run-on under the next object treat it as a boundary, as they do
  `trim_before`. New test `jump_before_comes_with_a_jump_and_no_cut_however_near`.
- `src/formats/mod.rs`: a run of a shape sewn as digitized
  (`Design::as_digitized`) that the plan comes to with a jump and no cut
  gets no tie-in: the thread wasn't cut, as in the file. Every other run is
  tied as before. New test
  `a_run_sewn_as_digitized_after_an_uncut_jump_gets_no_tie_in`.
  Only a run after another written in the same thread counts: the first
  written after a change of thread is tied in, even when the runs before it
  had nothing to write. New test
  `a_run_with_no_cut_after_a_change_of_thread_and_a_skipped_run_keeps_its_tie_in`.
- `src/document/build.rs`, `src/document/columns.rs`,
  `src/document/pathfinder.rs`: what the Knife, Break into Columns and the
  Pathfinder make of an object takes its `jump_before` on the first piece
  only, as it takes `trim_before`, and the Shape Builder's and Unite's new
  shape takes neither. New tests
  `the_knife_gives_a_jump_before_to_the_first_piece_only`,
  `the_columns_take_a_jump_before_on_the_first_only` and
  `what_is_made_takes_a_jump_before_on_its_first_piece_only`.

## 2026-11-29: PES files name the design's hoop (version 6)

- `src/formats/pes.rs`: `write_pes` and `write_pes_with` write version 6
  (`#PES0060`), the version that names the hoop's width and height in mm:
  version 1 can only say 100 x 100 or 130 x 180, so a design for any other
  hoop opened in PE-Design (or on a machine that reads the PES header) in a
  hoop it wasn't made for. New `pes_v6_from_stream`; `pes_from_stream`
  (version 1) stays. The PEC block, which machines sew from, is byte for byte
  version 1's. Laid out as PE-Design 6 writes its own files, checked field by
  field against version 6 files from PE-Design 6, Wilcom, Premier+ and My
  Editor (EmbroidePy samples, MIT). Where pyembroidery's version 6 writer
  differs from those files, the files win: the thread list holds each thread
  once with its exact color, the sewing segments and the color log point into
  it (not into the PEC palette), the design box is given on the 200 x 200 mm
  design page, the sewing-order list has one 8-byte entry per color change,
  and the colors after the PEC block are red, green, blue.
- `src/formats/mod.rs`: `ExportOptions::hoop_mm`, the hoop to name (`None`:
  the smallest of 100 x 100, 130 x 180, 160 x 260 and 200 x 300 that holds
  the design, else its size rounded up to 10 mm).
- `src/document/mod.rs`: `Settings::export_options` gives the document's hoop.
- `src/formats/plan.rs`: plan files are version 2 and carry the hoop, so a
  machine file written from one is still the app's own byte for byte;
  version 1 files still read (no hoop).

## 2026-11-30: PES version 6, review follow-up

- `src/formats/pes.rs`: tests for every field a version 6 file defines: all
  18 hoop and page values, each thread entry's strings, a box of half units
  (rounded half up on the page) with its translation, and a golden test that
  reads PE-Design 6's own `random1-brother-v6.pes`, writes it again on its
  130 x 180 hoop and checks the page values, thread colors, box,
  translation, sizes, thread codes, color log, sewing order and the color
  list and colors after the PEC block against PE-Design's. Two comments
  corrected. No change to what is written.
- `tests/data/pes/`: that file and its MIT licence (EmbroidePy samples);
  `NOTICE` names it.
## 2026-11-29: a JEF cut before a short move is kept

- `src/formats/more.rs`: JEF has no cut of its own; machines (and
  `read_jef`) take three jumps in a row as one (`JUMPS_FOR_TRIM`). A cut
  that a move follows was written as just the move's jumps, so a cut before
  a move of 25.4 mm or less (one or two jumps of at most 12.7 mm) was lost:
  the machine moved on with the thread. `jef_cut_jumps` pads such a cut with
  jumps of nothing to three, written before the move at the spot of the cut
  (pyembroidery's command trim), and the header counts them. A cut with no
  move gets three, as before; one before a longer move, a change of thread or
  the end gets none, as before. New test
  `a_cut_before_a_move_is_kept_in_every_format`;
  `a_cut_before_a_move_is_padded_to_three_jumps_in_jef` (was
  `a_cut_before_a_move_writes_nothing_more`, which held the lost cut) and
  `a_jef_header_counts_a_cut_with_no_move` cover the padding.

## 2026-12-09: distinguish opaque white ink from enclosed transparency

The embroidery Shapes tracer preserves alpha openings when retaining white. The vendored logo tracer keeps its existing knockout policy by default. A mixed badge regression covers both treatments in one trace.

## 2026-12-09: repeated ids and id edits in one pass

- `src/document/mod.rs`: `prepare_ids` (every open, paste and place) and
  `render_xml` (every save) gave a repeated id the next free `_#N` suffix by
  counting up from 2 each time, so n elements sharing an id cost n² lookups:
  20,000 (220 KB) took 14 s to open. Each base now remembers where its last
  search ended; the ids given are the same. Both then applied their edits one
  at a time from the end, moving the rest of the text for each: an edit per
  element of a large file took minutes. The new `splice` writes them in one
  pass, in the same order. New tests
  `ids_repeated_thousands_of_times_get_the_next_free_suffix` and
  `a_splice_matches_replacing_from_the_end`.

## 2026-12-10: VP3 threads start on their own stitches

- `src/formats/more.rs`: `write_vp3_with` wrote the design's center and each
  thread's start and end as offsets with `as i64`, which cuts the fraction
  off. An odd width or height puts the center on a half unit, and then a
  thread after the first, on one side of the center, was read back 0.1 mm
  from its stitches (the reader adds the cut center back to the cut offset).
  The center is now rounded to a whole unit and written as that, and each
  offset is rounded from it, so a reader lands every thread on its own
  stitches. A one-thread design and designs of even sizes are unchanged. New
  test `a_vp3_of_three_threads_reads_back_on_its_stitches`.
