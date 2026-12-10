use dear_imgui_rs as imgui;
use std::sync::{Mutex, OnceLock};

fn test_guard() -> std::sync::MutexGuard<'static, ()> {
    static GUARD: OnceLock<Mutex<()>> = OnceLock::new();
    GUARD.get_or_init(|| Mutex::new(())).lock().unwrap()
}

#[test]
fn shortcut_routing_apis_no_panic() {
    let _guard = test_guard();

    let mut ctx = imgui::Context::create();
    {
        let io = ctx.io_mut();
        io.set_display_size([800.0, 600.0]);
        io.set_delta_time(1.0 / 60.0);
    }
    ctx.font_atlas()
        .try_claim_legacy_renderer()
        .expect("legacy renderer font atlas should be available")
        .build();
    let _ = ctx.set_ini_filename::<std::path::PathBuf>(None);

    let ui = ctx.frame();

    let chord = imgui::KeyChord::new(imgui::Key::S).with_mods(imgui::KeyMods::CTRL);
    let _ = ui.is_key_chord_pressed(chord);
    let _ = ui.shortcut(chord);
    let _ = ui.shortcut_with_flags(
        chord,
        imgui::ShortcutRoute::Global(imgui::ShortcutGlobalRouteFlags::NONE),
    );

    ui.set_next_item_shortcut(chord);
    ui.set_next_item_shortcut_with_flags(
        chord,
        imgui::NextItemShortcutOptions::new()
            .route(imgui::ShortcutRoute::Global(
                imgui::ShortcutGlobalRouteFlags::OVER_ACTIVE,
            ))
            .tooltip(true),
    );
    let _ = ui.button("Save");
}

#[test]
fn input_flag_types_match_supported_imgui_subsets() {
    assert_eq!(
        imgui::ShortcutFlags::REPEAT.bits(),
        imgui::sys::ImGuiInputFlags_Repeat
    );
    assert_eq!(
        imgui::ShortcutRoute::Global(imgui::ShortcutGlobalRouteFlags::NONE).bits(),
        imgui::sys::ImGuiInputFlags_RouteGlobal
    );
    assert_eq!(
        imgui::ShortcutRoute::FocusedOverActive.bits(),
        imgui::sys::ImGuiInputFlags_RouteFocused | imgui::sys::ImGuiInputFlags_RouteOverActive
    );
    assert_eq!(
        imgui::ShortcutOptions::new()
            .flags(imgui::ShortcutFlags::REPEAT | imgui::ShortcutFlags::ROUTE_FROM_ROOT_WINDOW)
            .route(imgui::ShortcutRoute::Global(
                imgui::ShortcutGlobalRouteFlags::OVER_FOCUSED
                    | imgui::ShortcutGlobalRouteFlags::UNLESS_BG_FOCUSED,
            ))
            .bits(),
        imgui::sys::ImGuiInputFlags_Repeat
            | imgui::sys::ImGuiInputFlags_RouteFromRootWindow
            | imgui::sys::ImGuiInputFlags_RouteGlobal
            | imgui::sys::ImGuiInputFlags_RouteOverFocused
            | imgui::sys::ImGuiInputFlags_RouteUnlessBgFocused
    );

    assert_eq!(
        imgui::NextItemShortcutFlags::TOOLTIP.bits(),
        imgui::sys::ImGuiInputFlags_Tooltip
    );
    assert_eq!(
        imgui::NextItemShortcutOptions::new()
            .route(imgui::ShortcutRoute::Always)
            .tooltip(true)
            .bits(),
        imgui::sys::ImGuiInputFlags_RouteAlways | imgui::sys::ImGuiInputFlags_Tooltip
    );

    assert_eq!(
        imgui::ItemKeyOwnerFlags::LOCK_THIS_FRAME.bits(),
        imgui::sys::ImGuiInputFlags_LockThisFrame
    );
    assert_eq!(
        imgui::ItemKeyOwnerFlags::LOCK_UNTIL_RELEASE.bits(),
        imgui::sys::ImGuiInputFlags_LockUntilRelease
    );
    assert_eq!(
        imgui::ItemKeyOwnerFlags::COND_HOVERED.bits(),
        imgui::sys::ImGuiInputFlags_CondHovered
    );
    assert_eq!(
        imgui::ItemKeyOwnerFlags::COND_ACTIVE.bits(),
        imgui::sys::ImGuiInputFlags_CondActive
    );
}

#[test]
fn key_chord_enforces_dear_imgui_invariants_and_key_none_queries_are_safe() {
    let _guard = test_guard();

    assert!(imgui::KeyChord::is_valid_raw(
        imgui::sys::ImGuiKey_S | imgui::sys::ImGuiMod_Ctrl
    ));
    assert!(imgui::KeyChord::is_valid_raw(imgui::sys::ImGuiMod_Ctrl));
    assert!(imgui::KeyChord::try_from_raw(imgui::sys::ImGuiMod_Shift).is_some());

    // Reject Key::None, multi-modifier without a base key, out-of-range keys, and stray bits.
    for invalid in [
        0,
        imgui::sys::ImGuiKey_None,
        imgui::sys::ImGuiMod_Ctrl | imgui::sys::ImGuiMod_Shift,
        imgui::sys::ImGuiKey_NamedKey_BEGIN - 1,
        imgui::sys::ImGuiKey_NamedKey_END,
        -1,
        imgui::sys::ImGuiKey_A | 0x1_0000,
    ] {
        assert!(
            !imgui::KeyChord::is_valid_raw(invalid),
            "expected raw key chord 0x{invalid:X} to be rejected"
        );
        assert_eq!(imgui::KeyChord::try_from_raw(invalid), None);
    }

    assert_eq!(imgui::KeyChord::try_new(imgui::Key::None), None);
    assert_eq!(
        imgui::KeyChord::try_from(imgui::Key::None),
        Err(imgui::InvalidKeyChordError)
    );
    assert!(std::panic::catch_unwind(|| imgui::KeyChord::new(imgui::Key::None)).is_err());

    let single_mod = imgui::KeyChord::new(imgui::Key::ModCtrl);
    assert_eq!(
        single_mod.try_with_mods(imgui::KeyMods::empty()),
        Some(single_mod)
    );
    assert_eq!(
        single_mod.try_with_mods(imgui::KeyMods::CTRL),
        Some(single_mod)
    );
    assert_eq!(single_mod.try_with_mods(imgui::KeyMods::SHIFT), None);
    assert!(std::panic::catch_unwind(|| single_mod.with_mods(imgui::KeyMods::SHIFT)).is_err());

    let stray_mods = imgui::KeyMods::from_bits_retain(0x1_0000);
    assert_eq!(
        imgui::KeyChord::new(imgui::Key::A).try_with_mods(stray_mods),
        None
    );

    let mut ctx = imgui::Context::create();
    {
        let io = ctx.io_mut();
        io.set_display_size([800.0, 600.0]);
        io.set_delta_time(1.0 / 60.0);
    }
    ctx.font_atlas()
        .try_claim_legacy_renderer()
        .expect("legacy renderer font atlas should be available")
        .build();
    let _ = ctx.set_ini_filename::<std::path::PathBuf>(None);

    let ui = ctx.frame();
    assert!(!ui.is_key_down(imgui::Key::None));
    assert!(!ui.is_key_pressed(imgui::Key::None));
    assert!(!ui.is_key_pressed_with_repeat(imgui::Key::None, true));
    assert!(!ui.is_key_released(imgui::Key::None));
    assert_eq!(ui.get_key_pressed_amount(imgui::Key::None, 0.2, 0.1), 0);
    let _ = ui.button("KeyOwnerTarget");
    assert!(!ui.set_item_key_owner(imgui::Key::None));
    assert!(!ui.set_item_key_owner_with_flags(
        imgui::Key::None,
        imgui::ItemKeyOwnerFlags::LOCK_THIS_FRAME,
    ));

    // Unsupported bits injected via bitflags::from_bits_retain must panic in Rust rather than
    // reaching Dear ImGui assertions.
    let bad_shortcut_flags =
        imgui::ShortcutFlags::from_bits_retain(imgui::sys::ImGuiInputFlags_Tooltip);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = ui.shortcut_with_flags(imgui::KeyChord::new(imgui::Key::S), bad_shortcut_flags);
        }))
        .is_err()
    );
    let bad_route_flags =
        imgui::ShortcutGlobalRouteFlags::from_bits_retain(imgui::sys::ImGuiInputFlags_RouteFocused);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = imgui::ShortcutRoute::Global(bad_route_flags).bits();
        }))
        .is_err()
    );
    let bad_owner_flags =
        imgui::ItemKeyOwnerFlags::from_bits_retain(imgui::sys::ImGuiInputFlags_Repeat);
    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = ui.set_item_key_owner_with_flags(imgui::Key::A, bad_owner_flags);
        }))
        .is_err()
    );
}
