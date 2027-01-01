use reaper_fxgen::layout::{self, Accel, Fx, Gesture, Layout, Ring};

fn effects() -> Vec<Fx> {
    serde_yaml::from_str(include_str!("fixtures/layout_fx.yaml")).unwrap()
}

fn assigned(layout: &Layout, page: usize, widget: usize, gesture: Gesture) -> Option<i32> {
    layout.pages[page]
        .assignments
        .iter()
        .find(|item| item.widget == widget && item.gesture == gesture)
        .and_then(|item| {
            layout
                .source_params
                .iter()
                .find(|param| param.name == item.param)
                .map(|param| param.index)
        })
}

#[test]
fn default_layout_keeps_source_order_and_reserved_controls() {
    let fx = &effects()[0];
    let (layout, diagnostics) = layout::generate(fx, 16).unwrap();
    assert!(diagnostics.errors.is_empty());
    assert_eq!(layout.pages.len(), 1);
    assert_eq!(layout.pages[0].assignments[0].param, "Makeup");
    assert_eq!(layout.pages[0].assignments[0].name_override, None);
    for (widget, gesture, param) in [
        (1, Gesture::Normal, 0),
        (2, Gesture::Normal, 1),
        (3, Gesture::Normal, 2),
        (4, Gesture::Normal, 3),
        (5, Gesture::Click, 4),
        (16, Gesture::Click, 5),
        (16, Gesture::Shift, 6),
        (16, Gesture::ShiftClick, 7),
    ] {
        assert_eq!(assigned(&layout, 0, widget, gesture), Some(param));
    }
    assert_eq!(assigned(&layout, 0, 16, Gesture::Normal), None);
    let encoded = serde_yaml::to_string(&layout).unwrap();
    let decoded: Layout = serde_yaml::from_str(&encoded).unwrap();
    assert!(layout::validate(&decoded, fx).errors.is_empty());
    assert_eq!(serde_yaml::to_string(&decoded).unwrap(), encoded);
}

#[test]
fn shift_and_pages_are_filled_only_after_normal_capacity() {
    let fx = &effects()[1];
    let (layout, _) = layout::generate(fx, 4).unwrap();
    assert_eq!(layout.pages.len(), 4);
    assert_eq!(assigned(&layout, 0, 1, Gesture::Normal), Some(0));
    assert_eq!(assigned(&layout, 0, 2, Gesture::Click), Some(1));
    assert_eq!(assigned(&layout, 0, 3, Gesture::Normal), Some(2));
    assert_eq!(assigned(&layout, 0, 1, Gesture::Shift), Some(3));
    assert_eq!(assigned(&layout, 0, 2, Gesture::Shift), Some(4));
    assert_eq!(assigned(&layout, 0, 3, Gesture::Shift), Some(5));
    assert_eq!(assigned(&layout, 1, 1, Gesture::Normal), Some(6));
    for page in 0..layout.pages.len() {
        for (gesture, param) in [
            (Gesture::Click, 20),
            (Gesture::Shift, 21),
            (Gesture::ShiftClick, 22),
        ] {
            assert_eq!(assigned(&layout, page, 4, gesture), Some(param));
        }
    }
    let diagnostics = layout::validate(&layout, fx);
    assert!(diagnostics.errors.is_empty(), "{:?}", diagnostics.errors);
    assert!(diagnostics.warnings.iter().any(|w| w.contains("pages")));
    assert!(layout::generate(fx, 1).is_err());
    assert_eq!(layout::generate(fx, 24).unwrap().0.pages.len(), 1);
}

#[test]
fn page_capacity_boundaries_preserve_every_parameter() {
    let template = effects().remove(0);
    for (count, expected_pages) in [(0, 1), (15, 1), (16, 1), (30, 1), (31, 2)] {
        let mut fx = template.clone();
        let mut control = fx.params[0].clone();
        fx.params.retain(|p| p.name.starts_with("Reaper"));
        for index in 0..count {
            control.index = 100 + index;
            control.name = format!("Control {index}");
            fx.params.push(control.clone());
        }
        let (layout, _) = layout::generate(&fx, 16).unwrap();
        assert_eq!(layout.pages.len(), expected_pages);
        assert_eq!(
            layout
                .pages
                .iter()
                .flat_map(|page| &page.assignments)
                .filter(|a| {
                    layout
                        .source_params
                        .iter()
                        .any(|param| param.name == a.param && param.index >= 100)
                })
                .count(),
            count as usize,
        );
        assert!(layout::validate(&layout, &fx).errors.is_empty());
        if count > 0 {
            assert_eq!(assigned(&layout, 0, 1, Gesture::Normal), Some(100));
        }
    }
}

#[test]
fn source_order_is_preserved_even_if_indices_are_unsorted() {
    let mut fx = effects().remove(0);
    fx.params.swap(0, 3);
    let (layout, _) = layout::generate(&fx, 16).unwrap();
    assert_eq!(assigned(&layout, 0, 1, Gesture::Normal), Some(3));
    assert_eq!(assigned(&layout, 0, 4, Gesture::Normal), Some(0));
    assert!(layout::validate(&layout, &fx).warnings.is_empty());
}

#[test]
fn absent_reaper_parameters_leave_the_reserved_slot_empty() {
    let mut fx = effects().remove(0);
    fx.params.retain(|p| p.name != "ReaperWet");
    let (layout, diagnostics) = layout::generate(&fx, 16).unwrap();
    assert!(diagnostics
        .warnings
        .iter()
        .any(|w| w.contains("ReaperWet: missing")));
    assert_eq!(assigned(&layout, 0, 16, Gesture::Shift), None);
    assert_eq!(assigned(&layout, 0, 16, Gesture::ShiftClick), Some(7));
    assert!(layout::validate(&layout, &fx).errors.is_empty());
}

#[test]
fn reserved_roles_override_misleading_toggle_metadata() {
    let mut fx = effects().remove(0);
    fx.params
        .iter_mut()
        .find(|p| p.name == "ReaperWet")
        .unwrap()
        .is_toggle = true;
    let (layout, _) = layout::generate(&fx, 16).unwrap();
    assert_eq!(assigned(&layout, 0, 16, Gesture::Shift), Some(6));
    assert!(layout::validate(&layout, &fx).errors.is_empty());
}

#[test]
fn validate_edits_and_report_stale_and_unassigned_parameters() {
    let mut fx = effects().remove(0);
    let (mut layout, _) = layout::generate(&fx, 16).unwrap();
    let first = &mut layout.pages[0].assignments[0];
    first.name_override = Some("Custom".into());
    first.ring = Some(Ring::FromCenter);
    first.accel = Some(Accel::Center);
    let encoded = serde_yaml::to_string(&layout).unwrap();
    let widget = encoded.find("- widget:").unwrap();
    let param = encoded.find("  param:").unwrap();
    let name_override = encoded.find("name_override:").unwrap();
    let gesture = encoded.find("gesture:").unwrap();
    assert!(widget < param && param < name_override && name_override < gesture);
    assert!(layout::validate(&layout, &fx).errors.is_empty());

    layout.pages[0].assignments.remove(1);
    fx.params[0].max = 2.0;
    let diagnostics = layout::validate(&layout, &fx);
    assert!(diagnostics.errors.is_empty(), "{:?}", diagnostics.errors);
    assert!(diagnostics.warnings.iter().any(|w| w.contains("changed")));
    assert!(diagnostics
        .warnings
        .iter()
        .any(|w| w.contains("unassigned parameter 1")));

    fx.params[0].name = "Different".into();
    assert!(layout::validate(&layout, &fx)
        .errors
        .iter()
        .any(|e| e.contains("missing from source")));
    fx.params.remove(0);
    assert!(layout::validate(&layout, &fx)
        .errors
        .iter()
        .any(|e| e.contains("missing from source")));
}

#[test]
fn kind_change_diagnostic_includes_both_kinds() {
    let mut fx = effects().remove(0);
    let (layout, _) = layout::generate(&fx, 16).unwrap();
    fx.params[0].is_toggle = true;
    let diagnostics = layout::validate(&layout, &fx);
    assert!(
        diagnostics
            .errors
            .iter()
            .any(|error| { error.contains("Makeup") && error.contains("Continuous -> Toggle") }),
        "{:?}",
        diagnostics.errors
    );
}

#[test]
fn validate_detects_collisions_bad_overrides_and_reserved_misuse() {
    let fx = &effects()[0];
    let (mut layout, _) = layout::generate(fx, 16).unwrap();
    layout.pages[0].assignments[1].widget = 1;
    layout.pages[0].assignments[0].gesture = Gesture::Click;
    layout.pages[0].assignments[2].widget = 16;
    layout.pages[0].assignments[3].ring = Some(Ring::Point);
    layout.pages[0].assignments[3].gesture = Gesture::Click;
    let duplicate = layout.pages[0].assignments[1].clone();
    layout.pages[0].assignments.push(duplicate);
    let diagnostics = layout::validate(&layout, fx);
    assert!(diagnostics.errors.iter().any(|e| e.contains("duplicate")));
    assert!(diagnostics
        .errors
        .iter()
        .any(|e| e.contains("continuous parameter")));
    assert!(diagnostics
        .errors
        .iter()
        .any(|e| e.contains("rightmost widget")));
    assert!(diagnostics
        .errors
        .iter()
        .any(|e| e.contains("ring and accel")));
}

#[test]
fn existing_reserved_control_cannot_be_removed_from_a_page() {
    let fx = &effects()[0];
    let (mut layout, _) = layout::generate(fx, 16).unwrap();
    layout.pages[0]
        .assignments
        .retain(|a| a.param != "ReaperWet");
    assert!(layout::validate(&layout, fx)
        .errors
        .iter()
        .any(|e| e.contains("ReaperWet is not assigned")));
}

#[test]
fn new_parameters_warn_until_the_snapshot_and_layout_are_reviewed() {
    let mut fx = effects().remove(0);
    fx.params.retain(|p| p.name != "ReaperDelta");
    let (mut layout, _) = layout::generate(&fx, 16).unwrap();
    let mut added = fx.params[0].clone();
    added.index = 100;
    added.name = "New control".into();
    fx.params.push(added.clone());
    let mut new_reserved = fx.params[4].clone();
    new_reserved.index = 101;
    new_reserved.name = "ReaperDelta".into();
    fx.params.push(new_reserved);
    let diagnostics = layout::validate(&layout, &fx);
    assert!(diagnostics.errors.is_empty(), "{:?}", diagnostics.errors);
    assert!(diagnostics
        .warnings
        .iter()
        .any(|w| w.contains("unassigned parameter 100")));
    assert!(diagnostics
        .warnings
        .iter()
        .any(|w| w.contains("ReaperDelta is not assigned")));

    layout.pages[0]
        .assignments
        .push(reaper_fxgen::layout::Assignment {
            widget: 6,
            gesture: Gesture::Normal,
            param: added.name.clone(),
            name_override: None,
            ring: None,
            accel: None,
        });
    assert!(layout::validate(&layout, &fx)
        .errors
        .iter()
        .any(|e| e.contains("source snapshot")));
}

#[test]
fn duplicate_parameter_names_and_indices_are_errors() {
    let mut fx = effects().remove(0);
    fx.params[1].name = fx.params[0].name.clone();
    assert!(layout::generate(&fx, 16)
        .unwrap_err()
        .errors
        .iter()
        .any(|e| e.contains("duplicate parameter name")));
    let source_fx = effects().remove(0);
    let (layout, _) = layout::generate(&source_fx, 16).unwrap();
    let diagnostics = layout::validate(&layout, &fx);
    assert!(diagnostics
        .errors
        .iter()
        .any(|e| e.contains("duplicate parameter name")));
    let mut invalid_snapshot = layout.clone();
    invalid_snapshot.source_params[1].name = invalid_snapshot.source_params[0].name.clone();
    assert!(layout::validate(&invalid_snapshot, &source_fx)
        .errors
        .iter()
        .any(|e| e.contains("layout source snapshot: duplicate parameter name")));

    let mut fx = effects().remove(0);
    fx.params[1].index = fx.params[0].index;
    assert!(layout::generate(&fx, 16)
        .unwrap_err()
        .errors
        .iter()
        .any(|e| e.contains("duplicate parameter index")));
}

#[test]
fn warns_about_deprecated_enum_choices_without_removing_them() {
    let fx = &effects()[3];
    let (layout, _) = layout::generate(fx, 16).unwrap();
    assert_eq!(assigned(&layout, 0, 2, Gesture::Normal), Some(1));
    assert!(layout::validate(&layout, fx)
        .warnings
        .iter()
        .any(|w| w.contains("marked deprecated")));
}

#[test]
fn filenames_are_slugged_and_collisions_are_detectable() {
    assert_eq!(layout::filename("AU: Test"), "fx_au_test.yaml");
    assert_ne!(layout::filename("AU: Test"), layout::filename("VST: Test"));
    assert_eq!(layout::filename("Test A"), layout::filename("Test-A"));
    assert!(layout::filename(&"long plugin name".repeat(100)).len() < 100);
}
