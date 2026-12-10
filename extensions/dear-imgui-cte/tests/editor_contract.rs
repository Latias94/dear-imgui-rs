use dear_imgui_cte::{
    CteUiExt, Language, Palette, PaletteColor, Position, SearchOptions, Selection, SquiggleKind,
    SquiggleStyle, TextEditor, VisualPosition,
};
use dear_imgui_rs::{ChildFlags, Condition, Context, DrawCmd, MouseButton, WindowFlags};

fn render_context() -> Context {
    let mut context = Context::create();
    context.io_mut().set_display_size([640.0, 480.0]);
    context.io_mut().set_delta_time(1.0 / 60.0);
    context
        .font_atlas()
        .try_claim_legacy_renderer()
        .expect("headless CTE tests require the legacy font-atlas capability")
        .build();
    context
}

fn render_editor_host(
    context: &mut Context,
    editor: &mut TextEditor,
    initial_position: Option<[f32; 2]>,
) -> ([f32; 2], [f32; 2]) {
    let ui = context.frame();
    let window = ui
        .window("CTE interaction host")
        .size([420.0, 240.0], Condition::Always)
        .flags(WindowFlags::NO_SAVED_SETTINGS);
    let window = if let Some(position) = initial_position {
        window.position(position, Condition::Always)
    } else {
        window
    };

    let snapshot = window
        .build(|| {
            let window_position = ui.window_pos();
            let editor_origin = ui.cursor_screen_pos();
            ui.text_editor(editor, "Source")
                .build()
                .expect("editor render should succeed");
            (window_position, editor_origin)
        })
        .expect("host window should be visible");
    drop(context.render_legacy());
    snapshot
}

#[test]
fn editors_keep_configuration_and_document_state_independent() {
    let context = Context::create();
    let mut first = TextEditor::create(&context);
    let mut second = TextEditor::create(&context);

    first.set_text("alpha beta\nsecond line\nthird").unwrap();
    second.set_text("independent").unwrap();
    first.set_language(Some(Language::Cpp));
    second.set_language(Some(Language::Python));
    first.set_tab_size(2).unwrap();
    second.set_tab_size(8).unwrap();
    first.set_word_wrap_enabled(true);
    second.set_word_wrap_enabled(false);

    let mut first_palette = Palette::dark();
    first_palette.set(PaletteColor::Keyword, 0x1122_3344);
    first_palette.set(PaletteColor::CurrentLineHighlight, 0x5566_7788);
    first_palette.set(PaletteColor::CurrentLineHighlightBorder, 0x99aa_bbcc);
    first.set_palette(&first_palette).unwrap();
    second.set_palette(&Palette::light()).unwrap();

    assert_eq!(first.text().unwrap(), "alpha beta\nsecond line\nthird");
    assert_eq!(second.text().unwrap(), "independent");
    assert_eq!(first.language(), Some(Language::Cpp));
    assert_eq!(second.language(), Some(Language::Python));
    assert_eq!(first.language_name().unwrap(), "C++");
    assert_eq!(second.language_name().unwrap(), "Python");
    assert_eq!(first.tab_size(), 2);
    assert_eq!(second.tab_size(), 8);
    assert!(first.is_word_wrap_enabled());
    assert!(!second.is_word_wrap_enabled());
    assert_eq!(first.palette().get(PaletteColor::Keyword), 0x1122_3344);
    assert_eq!(
        first.palette().get(PaletteColor::CurrentLineHighlight),
        0x5566_7788
    );
    assert_eq!(
        first
            .palette()
            .get(PaletteColor::CurrentLineHighlightBorder),
        0x99aa_bbcc
    );
    assert_ne!(first.palette(), second.palette());
}

#[test]
fn upstream_configuration_defaults_remain_representable() {
    let context = Context::create();
    let mut editor = TextEditor::create(&context);

    assert!(!editor.is_smooth_scrolling_enabled());
    editor.set_smooth_scrolling_enabled(true);
    assert!(editor.is_smooth_scrolling_enabled());

    assert_eq!(editor.minimap_columns(), 0);
    editor.set_minimap_columns(48);
    assert_eq!(editor.minimap_columns(), 48);
    editor.set_minimap_columns(0);
    assert_eq!(editor.minimap_columns(), 0);
    editor.set_tab_size(255).unwrap();
    assert_eq!(editor.tab_size(), 255);

    assert!(editor.shows_current_line_highlight());
    assert!(editor.uses_short_tabs());
    editor.set_short_tabs(false);
    editor.set_show_current_line_highlight(false);
    assert!(!editor.uses_short_tabs());
    assert!(!editor.shows_current_line_highlight());
    assert!(editor.set_tab_size(256).is_err());
    assert!(editor.set_tab_size(usize::MAX).is_err());
    assert_eq!(editor.tab_size(), 255);

    assert_eq!(
        SearchOptions::default(),
        SearchOptions {
            case_sensitive: true,
            whole_word: false,
        }
    );
}

#[test]
fn registry_resolves_builtin_names_and_case_sensitive_extensions() {
    std::thread::scope(|scope| {
        for (extension, language) in [
            (".jl", Language::Julia),
            (".wgsl", Language::Wgsl),
            (".hpp", Language::Cpp),
            (".js", Language::JavaScript),
            (".sh", Language::Shell),
            (".gcode", Language::Gcode),
        ] {
            scope.spawn(move || assert_eq!(Language::from_extension(extension), Some(language)));
        }
    });
    for extension in [".JL", "wgsl", ".unknown", ".jl\0tail"] {
        assert_eq!(Language::from_extension(extension), None);
    }
    let context = Context::create();
    let mut editor = TextEditor::create(&context);
    for language in Language::ALL {
        editor.set_language(Some(language));
        assert_eq!(editor.language(), Some(language));
        let expected_definition_name = match language {
            // Upstream TextEditorLanguages.h registers "G-code" while TextEditorGcode.h sets name = "Gcode".
            Language::Gcode => "Gcode",
            other => other.name(),
        };
        assert_eq!(editor.language_name().unwrap(), expected_definition_name);
        assert_eq!(Language::from_name(language.name()), Some(language));
    }
    assert_eq!(Language::from_name("julia"), None);
    editor.set_language(None);
    assert_eq!(editor.language(), None);
}

#[test]
fn all_palette_slots_round_trip_through_the_native_editor() {
    let context = Context::create();
    let mut editor = TextEditor::create(&context);
    assert_eq!(PaletteColor::COUNT, 33);
    let colors = std::array::from_fn(|index| 0xff00_0000 | index as u32);
    editor.set_palette(&Palette::from_colors(colors)).unwrap();
    let palette = editor.palette();
    assert_eq!(palette.colors(), &colors);
    assert_eq!(palette.get(PaletteColor::CustomColor1), colors[24]);
    assert_eq!(palette.get(PaletteColor::CustomColor9), colors[32]);
}

#[test]
fn left_margin_moves_text_even_with_line_numbers_hidden() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    editor.set_text("ab").unwrap();
    editor.set_show_line_numbers(false);
    let mut origin = |margin| {
        editor.set_left_margin(margin);
        assert_eq!(editor.left_margin(), margin);
        let ui = context.frame();
        ui.text_editor(&mut editor, "margin")
            .size([400.0, 200.0])
            .build()
            .unwrap();
        let x = editor
            .document_to_screen(ui, Position::new(0, 0))
            .unwrap()
            .unwrap()[0];
        let next = editor
            .document_to_screen(ui, Position::new(0, 1))
            .unwrap()
            .unwrap()[0];
        drop(context.render_legacy());
        (x, next - x)
    };
    let (x, width) = origin(1);
    let (moved, _) = origin(4);
    assert!(width > 0.0);
    assert!((moved - x - 3.0 * width).abs() < 0.01);
}

#[test]
fn default_occurrence_search_preserves_upstream_case_sensitivity() {
    let context = Context::create();
    let mut editor = TextEditor::create(&context);
    editor.set_text("Beta beta").unwrap();

    editor
        .select_first_occurrence("beta", SearchOptions::default())
        .unwrap();

    assert_eq!(
        editor.main_cursor_selection(),
        Selection::new(Position::new(0, 5), Position::new(0, 9))
    );
}

#[test]
fn editing_navigation_diagnostics_and_undo_are_safe() {
    let context = Context::create();
    let mut editor = TextEditor::create(&context);
    editor.set_text("alpha beta\nsecond line\nthird").unwrap();

    let alpha = Selection::new(Position::new(0, 0), Position::new(0, 5));
    assert_eq!(editor.section_text(alpha).unwrap(), "alpha");
    editor.select_region(alpha).unwrap();
    assert_eq!(editor.main_cursor_selection(), alpha);
    editor.replace_section(alpha, "omega").unwrap();
    assert_eq!(editor.line_text(0).unwrap(), "omega beta");
    assert!(editor.can_undo());
    editor.undo();
    assert_eq!(editor.line_text(0).unwrap(), "alpha beta");
    assert!(editor.can_redo());
    editor.redo();

    editor
        .select_first_occurrence("beta", SearchOptions::default())
        .unwrap();
    assert!(editor.current_cursor_has_selection());
    editor.add_marker(1, 1, 2, "line", "text").unwrap();
    assert!(editor.has_markers());
    editor
        .add_squiggle(
            Selection::new(Position::new(1, 0), Position::new(1, 6)),
            SquiggleKind::new(7),
            0xFF00_00FF,
            "diagnostic",
            SquiggleStyle::Wave,
        )
        .unwrap();
    assert!(editor.has_squiggles());
    editor.clear_squiggles_of_kind(SquiggleKind::new(7));
    editor.clear_markers();
    assert!(!editor.has_markers());

    editor.select_line(1).unwrap();
    editor.indent_lines();
    editor.deindent_lines();
    editor.toggle_comments();
    editor.toggle_comments();
    editor.scroll_to_line(2, Default::default()).unwrap();
    editor.set_cursor(Position::new(2, 5)).unwrap();
    assert_eq!(editor.current_cursor_position(), Position::new(2, 5));
}

#[test]
fn inclusive_line_selection_includes_the_last_requested_line() {
    let context = Context::create();
    let mut editor = TextEditor::create(&context);
    editor.set_text("first\nsecond\n最後").unwrap();

    for (start, end, expected) in [
        (1, 1, "second\n"),
        (0, 1, "first\nsecond\n"),
        (1, 2, "second\n最後"),
        (2, 2, "最後"),
    ] {
        editor.select_lines(start, end).unwrap();
        assert_eq!(editor.cursor_text(0).unwrap(), expected);
    }
    assert!(editor.select_lines(2, 1).is_err());
    assert!(editor.select_lines(1, 3).is_err());
    assert_eq!(editor.cursor_text(0).unwrap(), "最後");
}

#[test]
fn whole_word_occurrences_do_not_select_identifier_substrings() {
    let context = Context::create();
    let mut editor = TextEditor::create(&context);
    editor.set_text("cat cats cat").unwrap();
    let first = Selection::new(Position::new(0, 0), Position::new(0, 3));

    editor.select_region(first).unwrap();
    editor.add_next_occurrence_with_whole_word(true);
    assert_eq!(editor.cursor_count(), 2);
    assert_eq!(
        editor.cursor_selection(1).unwrap(),
        Selection::new(Position::new(0, 9), Position::new(0, 12))
    );

    editor.select_region(first).unwrap();
    editor.select_all_occurrences_with_whole_word(true);
    assert_eq!(editor.cursor_count(), 2);

    editor.select_region(first).unwrap();
    editor.select_all_occurrences();
    assert_eq!(editor.cursor_count(), 3);
}

#[test]
fn whole_word_boundaries_leave_punctuation_and_whitespace_in_place() {
    let context = Context::create();
    let mut editor = TextEditor::create(&context);
    editor.set_text("abc  !!def").unwrap();
    assert_eq!(
        editor.word_start(Position::new(0, 2)).unwrap(),
        Position::new(0, 0)
    );
    assert_eq!(
        editor.word_end(Position::new(0, 0)).unwrap(),
        Position::new(0, 3)
    );
    let whitespace = Position::new(0, 4);
    assert_eq!(editor.word_start(whitespace).unwrap(), whitespace);
    assert_eq!(editor.word_end(whitespace).unwrap(), whitespace);
    let punctuation = Position::new(0, 6);
    assert_eq!(editor.word_start(punctuation).unwrap(), punctuation);
    assert_eq!(editor.word_end(punctuation).unwrap(), punctuation);
}

#[test]
fn two_editors_render_across_multiple_frames() {
    let mut context = render_context();
    let mut first = TextEditor::create(&context);
    let mut second = TextEditor::create(&context);
    first.set_text("first").unwrap();
    second.set_text("second").unwrap();

    for _ in 0..2 {
        let ui = context.frame();
        assert!(
            ui.text_editor(&mut first, "First")
                .size([300.0, 160.0])
                .build()
                .is_ok()
        );
        assert!(
            ui.text_editor(&mut second, "Second")
                .size([300.0, 160.0])
                .build()
                .is_ok()
        );
        drop(context.render_legacy());
    }

    assert_eq!(first.text().unwrap(), "first");
    assert_eq!(second.text().unwrap(), "second");
    assert!(first.line_height().is_some_and(|value| value > 0.0));
    assert!(first.glyph_width().is_some_and(|value| value > 0.0));
}

#[test]
fn current_line_highlight_tracks_the_visible_text_area_when_moved_and_scrolled() {
    const HIGHLIGHT: u32 = 0xff63_21a9;

    fn render_highlight(
        context: &mut Context,
        editor: &mut TextEditor,
        host_x: f32,
    ) -> ([f32; 4], [f32; 4], [f32; 2], f32) {
        let ui = context.frame();
        let (text_origin, right_edge) = ui
            .window("Highlight host")
            .position([host_x, 40.0], Condition::Always)
            .size([420.0, 240.0], Condition::Always)
            .flags(WindowFlags::NO_SAVED_SETTINGS)
            .build(|| {
                ui.text_editor(editor, "Source")
                    .size([380.0, 180.0])
                    .build()
                    .unwrap();
                (
                    editor
                        .document_to_screen(ui, Position::default())
                        .unwrap()
                        .unwrap(),
                    ui.item_rect_max()[0],
                )
            })
            .expect("the editor host should be visible");

        let frame = context.render_legacy();
        let mut highlight = None;
        for list in frame.draw_lists() {
            for command in list.commands() {
                let DrawCmd::Elements { count, cmd_params } = command else {
                    continue;
                };
                let positions: Vec<_> = list.idx_buffer()
                    [cmd_params.idx_offset..cmd_params.idx_offset + count]
                    .iter()
                    .map(|&index| &list.vtx_buffer()[cmd_params.vtx_offset + usize::from(index)])
                    .filter(|vertex| vertex.col == HIGHLIGHT)
                    .map(|vertex| vertex.pos)
                    .collect();
                if positions.is_empty() {
                    continue;
                }
                assert!(
                    highlight.is_none(),
                    "one current line should emit one highlight"
                );
                assert_eq!(
                    positions.len(),
                    6,
                    "the highlight should be one filled quad"
                );
                let bounds = positions.iter().fold(
                    [
                        f32::INFINITY,
                        f32::INFINITY,
                        f32::NEG_INFINITY,
                        f32::NEG_INFINITY,
                    ],
                    |[left, top, right, bottom], &[x, y]| {
                        [left.min(x), top.min(y), right.max(x), bottom.max(y)]
                    },
                );
                highlight = Some((bounds, cmd_params.clip_rect));
            }
        }
        let (bounds, clip) = highlight.expect("the default current-line highlight must be drawn");
        (bounds, clip, text_origin, right_edge)
    }

    let mut context = render_context();
    context.io_mut().set_display_size([1600.0, 600.0]);
    let mut editor = TextEditor::create(&context);
    editor.set_text(&"long_line ".repeat(40)).unwrap();
    editor.set_show_minimap(false);
    editor.set_word_wrap_enabled(false);
    assert!(editor.shows_current_line_highlight());
    assert!(!editor.any_cursor_has_selection());
    let mut palette = Palette::dark();
    palette.set(PaletteColor::CurrentLineHighlight, HIGHLIGHT);
    palette.set(PaletteColor::CurrentLineHighlightBorder, 0);
    editor.set_palette(&palette).unwrap();

    render_highlight(&mut context, &mut editor, 20.0);
    let (initial, _, initial_origin, initial_right) =
        render_highlight(&mut context, &mut editor, 20.0);
    assert!((initial[0] - initial_origin[0]).abs() < 0.01);
    assert!((initial[2] - initial_right).abs() < 0.01);

    let (moved, moved_clip, moved_origin, moved_right) =
        render_highlight(&mut context, &mut editor, 800.0);
    assert!((moved[0] - initial[0] - 780.0).abs() < 0.01);
    assert!((moved[2] - initial[2] - 780.0).abs() < 0.01);
    assert!((moved[0] - moved_origin[0]).abs() < 0.01);
    assert!((moved[2] - moved_right).abs() < 0.01);
    assert!(moved[0] >= moved_clip[0] && moved[2] <= moved_clip[2]);

    editor.set_cursor(Position::new(0, 200)).unwrap();
    render_highlight(&mut context, &mut editor, 800.0);
    let (scrolled, scrolled_clip, scrolled_origin, _) =
        render_highlight(&mut context, &mut editor, 800.0);
    assert!(
        editor.first_visible_column() > 0,
        "the fixture must scroll horizontally"
    );
    assert!(scrolled_origin[0] < moved_origin[0] - editor.glyph_width().unwrap());
    assert_eq!(
        scrolled, moved,
        "the background must stay fixed as text scrolls"
    );
    assert_eq!(scrolled_clip, moved_clip);
    assert!(!editor.any_cursor_has_selection());
}

#[test]
fn screen_coordinates_require_a_visible_render_in_the_current_frame() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    editor.set_text("alpha\nbeta").unwrap();

    for frame in 0..3 {
        let ui = context.frame();
        assert_eq!(
            editor.document_to_screen(ui, Position::default()).unwrap(),
            None
        );
        ui.window("Coordinate host")
            .position([20.0, 20.0], Condition::Always)
            .size([420.0, 240.0], Condition::Always)
            .flags(WindowFlags::NO_SAVED_SETTINGS)
            .build(|| {
                ui.text_editor(&mut editor, "Source")
                    .size([380.0, 180.0])
                    .build()
                    .unwrap();
                let origin = editor
                    .document_to_screen(ui, Position::default())
                    .unwrap()
                    .expect("visible render should initialize screen coordinates");
                let adjacent = editor
                    .document_to_screen(ui, Position::new(0, 1))
                    .unwrap()
                    .unwrap();
                let next_line = editor
                    .document_to_screen(ui, Position::new(1, 0))
                    .unwrap()
                    .unwrap();
                assert!(origin.iter().all(|coordinate| coordinate.is_finite()));
                assert!((adjacent[0] - origin[0] - editor.glyph_width().unwrap()).abs() < 0.001);
                assert!((next_line[1] - origin[1] - editor.line_height().unwrap()).abs() < 0.001);

                if frame == 1 {
                    editor.set_text("changed\ntext").unwrap();
                    assert_eq!(
                        editor.document_to_screen(ui, Position::default()).unwrap(),
                        None
                    );
                } else if frame == 2 {
                    editor.set_word_wrap_enabled(true);
                    assert_eq!(
                        editor.document_to_screen(ui, Position::default()).unwrap(),
                        None
                    );
                }
            });
        drop(context.render_legacy());
    }
}

#[test]
fn decorator_width_changes_invalidate_screen_coordinates_until_rendered() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    editor.set_text("alpha").unwrap();
    let mut original_x = 0.0;
    let mut decorated_x = 0.0;

    for frame in 0..5 {
        let ui = context.frame();
        ui.window("Decorator coordinate host")
            .position([20.0, 20.0], Condition::Always)
            .size([420.0, 240.0], Condition::Always)
            .flags(WindowFlags::NO_SAVED_SETTINGS)
            .build(|| {
                ui.text_editor(&mut editor, "Source")
                    .size([380.0, 180.0])
                    .build()
                    .unwrap();
                let x = editor
                    .document_to_screen(ui, Position::default())
                    .unwrap()
                    .unwrap()[0];
                match frame {
                    0 => {
                        original_x = x;
                        editor.set_line_decorator(3, |_, _| {}).unwrap();
                    }
                    1 => {
                        assert!(x > original_x);
                        decorated_x = x;
                        editor.set_line_decorator(5, |_, _| {}).unwrap();
                    }
                    2 => {
                        assert!(x > decorated_x);
                        editor.clear_line_decorator().unwrap();
                    }
                    3 => {
                        assert!((x - original_x).abs() < 0.001);
                        editor.set_line_decorator(4, |_, _| {}).unwrap();
                    }
                    4 => {
                        assert!(x > original_x);
                        editor.clear_callbacks().unwrap();
                    }
                    _ => unreachable!(),
                }
                assert_eq!(
                    editor.document_to_screen(ui, Position::default()).unwrap(),
                    None
                );
            });
        drop(context.render_legacy());
    }
}

#[test]
fn layout_dependent_mouse_queries_are_safe_before_visible_layout() {
    let context = Context::create();
    let editor = TextEditor::create(&context);
    let mouse_position = [8.0, 8.0];

    assert_eq!(editor.line_height(), None);
    assert_eq!(editor.glyph_width(), None);
    assert!(!editor.is_mouse_over_glyph(mouse_position).unwrap());
    assert!(!editor.is_mouse_over_text_area(mouse_position).unwrap());
    assert_eq!(
        editor.position_at_mouse(mouse_position).unwrap(),
        Position::default()
    );
    assert_eq!(editor.word_at_mouse(mouse_position).unwrap(), "");
}

#[test]
fn layout_dependent_mouse_queries_are_invalidated_after_document_changes() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    let text = (0..100)
        .map(|line| format!("line {line} with enough text"))
        .collect::<Vec<_>>()
        .join("\n");
    editor.set_text(&text).unwrap();

    let (_, editor_origin) = render_editor_host(&mut context, &mut editor, Some([80.0, 80.0]));
    let mouse_position = [editor_origin[0] + 12.0, editor_origin[1] + 12.0];
    assert!(editor.line_height().is_some_and(|value| value > 0.0));
    assert!(editor.glyph_width().is_some_and(|value| value > 0.0));

    editor.set_text("short").unwrap();

    assert_eq!(editor.line_height(), None);
    assert_eq!(editor.glyph_width(), None);
    assert_eq!(editor.first_visible_row(), 0);
    assert_eq!(editor.last_visible_row(), 0);
    assert_eq!(editor.first_visible_column(), 0);
    assert_eq!(editor.last_visible_column(), 0);
    assert!(!editor.is_mouse_over_glyph(mouse_position).unwrap());
    assert!(!editor.is_mouse_over_text_area(mouse_position).unwrap());
    assert_eq!(
        editor.position_at_mouse(mouse_position).unwrap(),
        Position::default()
    );
    assert_eq!(editor.word_at_mouse(mouse_position).unwrap(), "");
    assert_eq!(
        editor.document_to_visual(Position::default()).unwrap(),
        VisualPosition::default()
    );
    assert_eq!(
        editor.visual_to_document(VisualPosition::new(99, 0)),
        Position::default()
    );
    assert!(!editor.is_position_visible(Position::default()).unwrap());
    assert!(!editor.is_visual_position_over_glyph(VisualPosition::new(99, 0)));

    render_editor_host(&mut context, &mut editor, None);
    assert!(editor.line_height().is_some_and(|value| value > 0.0));
    assert!(editor.glyph_width().is_some_and(|value| value > 0.0));
}

#[test]
fn drag_selection_stays_in_the_editor_instead_of_moving_its_host_window() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    editor
        .set_text("alpha beta gamma delta epsilon zeta eta theta")
        .unwrap();

    let (initial_window_position, editor_origin) =
        render_editor_host(&mut context, &mut editor, Some([80.0, 80.0]));

    let mut drag_points = None;
    'rows: for y_offset in (2..40).step_by(2) {
        let mut start = None;
        for x_offset in (2..320).step_by(2) {
            let mouse_position = [
                editor_origin[0] + x_offset as f32,
                editor_origin[1] + y_offset as f32,
            ];
            if !editor.is_mouse_over_glyph(mouse_position).unwrap() {
                continue;
            }

            let position = editor.position_at_mouse(mouse_position).unwrap();
            if position.line != 0 || position.column < 2 {
                continue;
            }

            let (start_position, start_mouse) = *start.get_or_insert((position, mouse_position));
            if position.column >= start_position.column + 5 {
                drag_points = Some((start_mouse, mouse_position));
                break 'rows;
            }
        }
    }
    let (press_position, drag_position) =
        drag_points.expect("the rendered first line should expose draggable glyphs");

    context.io_mut().add_mouse_pos_event(press_position);
    let (hovered_window_position, _) = render_editor_host(&mut context, &mut editor, None);

    context
        .io_mut()
        .add_mouse_button_event(MouseButton::Left, true);
    let (pressed_window_position, _) = render_editor_host(&mut context, &mut editor, None);

    context.io_mut().add_mouse_pos_event(drag_position);
    let (dragged_window_position, _) = render_editor_host(&mut context, &mut editor, None);

    context
        .io_mut()
        .add_mouse_button_event(MouseButton::Left, false);
    let (released_window_position, _) = render_editor_host(&mut context, &mut editor, None);

    assert_eq!(hovered_window_position, initial_window_position);
    assert_eq!(pressed_window_position, initial_window_position);
    assert_eq!(dragged_window_position, initial_window_position);
    assert_eq!(released_window_position, initial_window_position);
    assert!(editor.current_cursor_has_selection());
    assert!(!editor.main_cursor_selection().is_empty());
}

#[test]
fn render_builder_rejects_invalid_values_before_native_rendering() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    let ui = context.frame();

    assert!(matches!(
        ui.text_editor(&mut editor, "bad\0title").build(),
        Err(dear_imgui_cte::CteError::InteriorNul { .. })
    ));
    assert!(matches!(
        ui.text_editor(&mut editor, "bad size")
            .size([f32::NAN, 10.0])
            .build(),
        Err(dear_imgui_cte::CteError::NonFinite { .. })
    ));
    assert!(matches!(
        ui.text_editor(&mut editor, "bad flags")
            .child_flags(ChildFlags::from_bits_retain(u32::MAX))
            .build(),
        Err(dear_imgui_cte::CteError::InvalidValue { .. })
    ));

    drop(context.render_legacy());
}

#[test]
fn wide_glyph_columns_keep_cursor_mapping_and_tabs_consistent() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    let source = "a\u{4e2d}b\t\u{65e5}\u{672c}\u{8a9e}\n\u{d55c}\u{ae00}\u{ff21}\nASCII";
    editor.set_text(source).unwrap();
    editor.set_tab_size(4).unwrap();
    for wrap in [false, true] {
        editor.set_word_wrap_enabled(wrap);
        for _ in 0..2 {
            render_editor_host(&mut context, &mut editor, Some([0.0, 0.0]));
        }
        for (line, columns) in [
            (0, &[0, 1, 3, 4, 8, 10, 12, 14][..]),
            (1, &[0, 2, 4, 6][..]),
            (2, &[0, 1, 2, 3, 4, 5][..]),
        ] {
            for (index, &column) in columns.iter().enumerate() {
                let document = Position::new(line, index);
                let visual = VisualPosition::new(line, column);
                assert_eq!(editor.document_to_visual(document).unwrap(), visual);
                assert_eq!(editor.visual_to_document(visual), document);
            }
        }
        assert_eq!(
            editor.visual_to_document(VisualPosition::new(0, 2)),
            Position::new(0, 1)
        );
        assert_eq!(editor.text().unwrap(), source);
    }

    editor.set_text(&"\u{4e2d}".repeat(120)).unwrap();
    for _ in 0..2 {
        render_editor_host(&mut context, &mut editor, Some([0.0, 0.0]));
    }
    assert!(
        editor
            .document_to_visual(Position::new(0, 120))
            .unwrap()
            .row
            > 0
    );
    for index in 0..=120 {
        let document = Position::new(0, index);
        let visual = editor.document_to_visual(document).unwrap();
        assert_eq!(visual.column % 2, 0);
        assert_eq!(editor.visual_to_document(visual), document);
    }
}

#[test]
fn maximum_tab_width_preserves_visual_column_mapping() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    editor.set_text("a\tb").unwrap();
    editor.set_word_wrap_enabled(false);
    editor.set_tab_size(255).unwrap();
    assert!(editor.set_tab_size(256).is_err());
    for _ in 0..2 {
        render_editor_host(&mut context, &mut editor, Some([0.0, 0.0]));
    }
    for (index, column) in [(0, 0), (1, 1), (2, 255), (3, 256)] {
        let position = Position::new(0, index);
        let visual = VisualPosition::new(0, column);
        assert_eq!(editor.document_to_visual(position).unwrap(), visual);
        assert_eq!(editor.visual_to_document(visual), position);
    }
}

#[test]
fn unicode_width_queries_cover_fullwidth_ranges_and_table_edges() {
    for (codepoint, width) in [
        (0x10ff, 1),
        (0x1100, 2),
        (0x115f, 2),
        (0x1160, 1),
        (0x2fff, 2),
        (0x3000, 2),
        (0x303e, 2),
        (0x303f, 1),
        (0xfe6b, 2),
        (0xfe6c, 1),
        (0xff00, 1),
        (0xff01, 2),
        (0xff21, 2),
        (0xff60, 2),
        (0xff61, 1),
        (0xffdf, 1),
        (0xffe0, 2),
        (0xffe6, 2),
        (0xffe7, 1),
        (0xffff, 1),
        (0x10000, 1),
        (0x16fdf, 1),
        (0x16fe0, 2),
        (0x16fe4, 2),
        (0x16fe5, 1),
        (0x2fffd, 2),
        (0x2fffe, 1),
        (0x30000, 2),
        (0x3fffd, 2),
        (0x3fffe, 1),
        (0x10ffff, 1),
    ] {
        assert_eq!(
            unsafe { dear_imgui_cte_sys::CodePoint_getGlyphWidth(codepoint) },
            width,
            "unexpected grid width for U+{codepoint:04X}"
        );
    }
}

#[test]
fn fullwidth_range_endpoints_reserve_two_columns_in_the_editor() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    let text = "\u{ff01}\u{ff60}\u{ffe0}\u{ffe6}";
    editor.set_text(text).unwrap();
    for wrap in [false, true] {
        editor.set_word_wrap_enabled(wrap);
        for _ in 0..2 {
            render_editor_host(&mut context, &mut editor, Some([0.0, 0.0]));
        }
        for index in 0..=4 {
            let document = Position::new(0, index);
            let visual = VisualPosition::new(0, index * 2);
            assert_eq!(editor.document_to_visual(document).unwrap(), visual);
            assert_eq!(editor.visual_to_document(visual), document);
            if index < 4 {
                assert_eq!(
                    editor.visual_to_document(VisualPosition::new(0, index * 2 + 1)),
                    document
                );
            }
        }
        assert_eq!(editor.text().unwrap(), text);
    }
}

#[test]
fn key_mappings_custom_function_and_transaction_aggregation_work() {
    use dear_imgui_cte::{EditorFunction, KeyMapping, PaletteColor};
    use dear_imgui_rs::{Key, KeyChord, KeyMods};
    use std::{cell::RefCell, rc::Rc};

    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    let mut mappings = editor.key_mappings().unwrap();
    assert!(!mappings.entries().is_empty());

    let custom_chord = KeyChord::new(Key::F13);
    mappings.insert(custom_chord, false, EditorFunction::Custom);
    mappings.remove_function(EditorFunction::OpenFindReplace);
    editor.set_key_mappings(&mappings).unwrap();

    let updated = editor.key_mappings().unwrap();
    assert!(updated.entries().contains(&KeyMapping::new(
        custom_chord,
        false,
        EditorFunction::Custom
    )));
    assert!(
        !updated
            .entries()
            .iter()
            .any(|entry| entry.function == EditorFunction::OpenFindReplace)
    );

    let fired: Rc<RefCell<Vec<KeyChord>>> = Rc::new(RefCell::new(Vec::new()));
    let fired_cb = Rc::clone(&fired);
    editor
        .set_custom_function_callback(move |chord| {
            fired_cb.borrow_mut().push(chord);
        })
        .unwrap();

    render_editor_host(&mut context, &mut editor, None);
    editor.focus();
    render_editor_host(&mut context, &mut editor, None);
    context.io_mut().add_focus_event(true);
    context.io_mut().add_key_event(Key::F13, true);
    render_editor_host(&mut context, &mut editor, None);
    context.io_mut().add_key_event(Key::F13, false);
    render_editor_host(&mut context, &mut editor, None);
    assert_eq!(fired.borrow().as_slice(), &[custom_chord]);

    editor.reset_key_mappings().unwrap();
    assert!(
        editor
            .key_mappings()
            .unwrap()
            .entries()
            .iter()
            .any(|entry| entry.function == EditorFunction::OpenFindReplace)
    );

    editor.set_language(Some(Language::Cpp));
    editor.set_text("std::vector").unwrap();
    render_editor_host(&mut context, &mut editor, None);
    assert_eq!(
        editor.color_at(Position::new(0, 3)).unwrap(),
        PaletteColor::QualifiedSeparator
    );
    assert!(editor.is_valid_position(Position::new(0, 5)));
    assert!(!editor.is_valid_position(Position::new(10, 0)));
    assert_eq!(
        editor.normalize_position(Position::new(10, 50)),
        Position::new(0, 11)
    );

    editor.aggregate_transactions(|editor| {
        editor
            .insert_section_text(Position::new(0, 11), "<int>")
            .unwrap();
        editor.aggregate_transactions(|editor| {
            editor
                .insert_section_text(Position::new(0, 16), " v;")
                .unwrap();
        });
    });
    assert_eq!(editor.text().unwrap(), "std::vector<int> v;");
    editor.undo();
    assert_eq!(editor.text().unwrap(), "std::vector");

    editor.replace_all_text("int x = 1;").unwrap();
    assert_eq!(editor.text().unwrap(), "int x = 1;");
    assert!(editor.can_undo());

    editor.set_find_caps_button_label("Case").unwrap();
    editor.set_find_whole_word_button_label("Word").unwrap();
    editor.set_find_close_button_label("Close").unwrap();

    let mut diff = dear_imgui_cte::TextDiff::create(&context);
    assert!(diff.uses_short_tabs());
    diff.set_short_tabs(false);
    assert!(!diff.uses_short_tabs());

    let _ = KeyMods::CTRL;
}

#[test]
fn key_mappings_defaults_binds_target_context_and_bridge_rejects_invalid_chords() {
    use dear_imgui_cte::{EditorFunction, KeyMappings};
    use dear_imgui_cte_sys as cte_sys;
    use dear_imgui_rs::{Key, KeyChord, KeyMods};

    let mut mac_ctx = render_context();
    mac_ctx.io_mut().set_config_macosx_behaviors(true);

    let mut win_ctx = render_context();
    win_ctx.io_mut().set_config_macosx_behaviors(false);

    // Even with win_ctx created most recently, KeyMappings::defaults(&mac_ctx) must bind mac_ctx.
    let mac_defaults = KeyMappings::defaults(&mac_ctx).unwrap();
    let win_defaults = KeyMappings::defaults(&win_ctx).unwrap();
    let mac_autocomplete = mac_defaults
        .entries()
        .iter()
        .find(|entry| entry.function == EditorFunction::TriggerAutoComplete)
        .expect("mac defaults include TriggerAutoComplete");
    let win_autocomplete = win_defaults
        .entries()
        .iter()
        .find(|entry| entry.function == EditorFunction::TriggerAutoComplete)
        .expect("win defaults include TriggerAutoComplete");
    assert_eq!(
        mac_autocomplete.key_chord,
        KeyChord::new(Key::Space).with_mods(KeyMods::SUPER)
    );
    assert_eq!(
        win_autocomplete.key_chord,
        KeyChord::new(Key::Space).with_mods(KeyMods::CTRL)
    );

    // Defense-in-depth: raw sys bridge must reject invalid ImGuiKeyChords as well.
    unsafe {
        let raw = cte_sys::dear_imgui_cte_key_mappings_create_empty();
        assert!(!raw.is_null());
        assert_eq!(cte_sys::dear_imgui_cte_key_mappings_count(raw), 0);
        for invalid in [
            0,
            dear_imgui_rs::sys::ImGuiMod_Ctrl | dear_imgui_rs::sys::ImGuiMod_Shift,
            99999,
        ] {
            assert_eq!(
                cte_sys::dear_imgui_cte_key_mappings_insert(raw, invalid, false, cte_sys::custom),
                cte_sys::DearImGuiCteStatus_InvalidValue
            );
        }
        assert_eq!(cte_sys::dear_imgui_cte_key_mappings_count(raw), 0);
        cte_sys::dear_imgui_cte_key_mappings_destroy(raw);
    }
}

#[test]
fn transaction_aggregation_cancels_on_undo_redo_and_unwind_without_stale_cursors() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    editor.set_text("line0\nline1\nline2").unwrap();
    editor.set_cursor(Position::new(2, 5)).unwrap();
    editor
        .insert_section_text(Position::new(2, 5), "X")
        .unwrap();
    editor
        .insert_section_text(Position::new(2, 6), "Y")
        .unwrap();
    assert_eq!(editor.undo_index(), 2);

    // Reproduces the upstream stale-aggregationBefore hazard: undo rewinds undoIndex while
    // aggregating, then replace_all_text shrinks the document from 3 lines to 1 line and further
    // edits push undoIndex past the old aggregationIndex. Cancelling aggregation on undo prevents
    // EndTransactionAggregation from attaching out-of-bounds line-2 cursors to the 1-line document.
    editor.aggregate_transactions(|editor| {
        editor.undo();
        editor.undo();
        editor.replace_all_text("a").unwrap();
        editor
            .insert_section_text(Position::new(0, 1), "b")
            .unwrap();
        editor
            .insert_section_text(Position::new(0, 2), "c")
            .unwrap();
    });
    assert_eq!(editor.text().unwrap(), "abc");
    editor.undo();
    assert_eq!(editor.text().unwrap(), "ab");
    assert_eq!(editor.line_count(), 1);
    assert!(editor.is_valid_position(editor.main_cursor_position()));
    editor
        .insert_section_text(Position::new(0, 2), "!")
        .unwrap();
    assert_eq!(editor.text().unwrap(), "ab!");
    render_editor_host(&mut context, &mut editor, None);

    // Panic unwind inside aggregate_transactions must cancel native aggregation so later edits
    // are not accidentally merged with pre-panic edits.
    editor.set_text("base").unwrap();
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        editor.aggregate_transactions(|editor| {
            editor
                .insert_section_text(Position::new(0, 4), "_one")
                .unwrap();
            panic!("abort aggregation scope");
        });
    }));
    assert!(panicked.is_err());
    editor
        .insert_section_text(Position::new(0, 8), "_two")
        .unwrap();
    assert_eq!(editor.text().unwrap(), "base_one_two");
    editor.undo();
    assert_eq!(editor.text().unwrap(), "base_one");
    editor.undo();
    assert_eq!(editor.text().unwrap(), "base");
}

#[test]
fn visual_position_queries_respect_layout_ready_and_gcode_name_round_trips() {
    let mut context = render_context();
    let mut editor = TextEditor::create(&context);
    editor.set_text("hello world").unwrap();

    // Before first visible render, visual layout queries return safe defaults.
    assert!(!editor.is_valid_visual_position(VisualPosition::new(0, 0)));
    assert_eq!(
        editor.normalize_visual_position(VisualPosition::new(5, 5)),
        VisualPosition::default()
    );

    render_editor_host(&mut context, &mut editor, None);
    assert!(editor.is_valid_visual_position(VisualPosition::new(0, 0)));
    assert_eq!(
        editor.normalize_visual_position(VisualPosition::new(5, 50)),
        VisualPosition::new(0, 11)
    );

    // After document invalidation and before next render, stale typeSetter rows are not exposed.
    editor.set_text("x").unwrap();
    assert!(!editor.is_valid_visual_position(VisualPosition::new(0, 5)));
    assert_eq!(
        editor.normalize_visual_position(VisualPosition::new(0, 5)),
        VisualPosition::default()
    );

    // Every built-in language's editor.language_name() round-trips through Language::from_name.
    for language in Language::ALL {
        editor.set_language(Some(language));
        let reported = editor.language_name().unwrap();
        assert_eq!(
            Language::from_name(&reported),
            Some(language),
            "Language::from_name({reported:?}) should round-trip to {language:?}"
        );
    }
}
