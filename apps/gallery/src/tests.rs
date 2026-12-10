//! Headless smoke tests for the gallery skeleton.

use rune::Env;

use crate::{Options, build_app};

#[test]
fn gallery_renders_every_group_in_the_sidebar() {
    let app = build_app(&Options::default());
    let mut runtime = app.headless_runtime((1080.0, 760.0), Env::new(false, 1.0));
    runtime.frame(0.0);
    for (group, _) in crate::scene::GROUP_LABELS {
        let key = format!("gallery-nav-{}", group.as_str());
        assert!(
            runtime.find(&key).is_some(),
            "sidebar must list group {key}: {:?}",
            runtime
                .elements()
                .into_iter()
                .filter_map(|e| e.key)
                .collect::<Vec<_>>()
        );
    }
    assert!(runtime.find("gallery").is_some(), "root key");
    assert!(runtime.find("gallery-menubar").is_some(), "menubar");
}

#[test]
fn selecting_a_group_switches_the_scene_list() {
    let app = build_app(&Options::default());
    let mut runtime = app.headless_runtime((1080.0, 760.0), Env::new(false, 1.0));
    runtime.frame(0.0);
    assert_eq!(runtime.state.group, crate::scene::GroupId::Tokens);
    runtime.update(|s, _| s.group = crate::scene::GroupId::Controls);
    runtime.frame(1.0 / 60.0);
    assert_eq!(runtime.state.group, crate::scene::GroupId::Controls);
    assert!(runtime.find("gallery-heading").is_some());
}

#[test]
fn unknown_scene_is_rejected() {
    let error = Options::from_args(["--scene".to_owned(), "nope/nope".to_owned()])
        .expect_err("unknown scene must be rejected");
    assert!(error.to_string().contains("unknown scene"), "{error}");
}

#[test]
fn known_scene_is_selected_at_startup() {
    let id = crate::scene::all()
        .first()
        .map(|scene| scene.id)
        .unwrap_or("tokens/kit");
    let options = Options::from_args([
        "--scene".to_owned(),
        id.to_owned(),
        "--theme".to_owned(),
        "dark".to_owned(),
    ])
    .expect("options");
    // The boot state is consumed by the first `App::new`, so this test builds
    // the app exactly once (other tests use `Options::default()`).
    let app = build_app(&options);
    let mut runtime = app.headless_runtime((1080.0, 760.0), Env::new(false, 1.0));
    runtime.frame(0.0);
    assert_eq!(runtime.state.scene, Some(id));
    assert_eq!(runtime.state.theme, app_theme::ThemeMode::Dark);
}

#[test]
fn every_scene_is_filed_under_its_group_module() {
    for (name, group, scenes) in crate::scenes::MODULES {
        for scene in *scenes {
            assert_eq!(
                scene.group, *group,
                "scene {} is filed under {name}",
                scene.id
            );
            assert!(
                scene.id.starts_with(&format!("{name}/")),
                "scene id {} must start with {name}/",
                scene.id
            );
        }
    }
}

#[test]
fn every_group_renders_its_scenes() {
    for (group, _) in crate::scene::GROUP_LABELS {
        let app = build_app(&Options::default());
        let mut runtime = app.headless_runtime((1080.0, 760.0), Env::new(false, 1.0));
        runtime.frame(0.0);
        runtime.update(move |s, _| s.group = *group);
        runtime.frame(1.0 / 60.0);
        for scene in crate::scene::in_group(*group) {
            let key = format!("scene-{}", scene.id);
            assert!(
                runtime.find(&key).is_some(),
                "group {} must render {key}",
                group.as_str()
            );
        }
    }
}
