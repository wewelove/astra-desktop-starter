//! Scenes for the `Feedback` group: spinners, loaders and progress indicators.

use rune::{El, col, row, text};
use rune_kit::{Kit, Loader, Progress, ProgressCircle, Skeleton, Spinner};

use crate::gallery::GalleryState;
use crate::scene::{GroupId, Scene};

/// `feedback/spinner`: the activity spinner in three sizes.
fn spinner(_state: &GalleryState, k: &Kit) -> El {
    row()
        .gap(16.0)
        .center_y()
        .child(Spinner::new().build(k))
        .child(Spinner::new().size(24.0).build(k))
        .child(Spinner::new().size(32.0).color(k.c.text_accent).build(k))
        .child(
            text("activity spinner")
                .font(k.ty.text_xsmall)
                .color(k.c.text_muted),
        )
}

/// `feedback/loader`: the ordinary loading ring.
fn loader(_state: &GalleryState, k: &Kit) -> El {
    row()
        .gap(16.0)
        .center_y()
        .child(Loader::new().build(k))
        .child(Loader::new().size(24.0).build(k))
        .child(Loader::new().size(32.0).fps(30.0).build(k))
        .child(text("loading").font(k.ty.text_xsmall).color(k.c.text_muted))
}

/// `feedback/progress`: linear bars with and without a label.
fn progress(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(8.0)
        .items_start()
        .child(Progress::new(Some(0.0)).build(k).w(260.0))
        .child(
            Progress::new(Some(0.42))
                .label("Uploading")
                .show_value()
                .build(k)
                .w(260.0),
        )
        .child(Progress::new(None).label("Indeterminate").build(k).w(260.0))
        .child(
            Progress::new(Some(1.0))
                .value_text("done")
                .build(k)
                .w(260.0),
        )
}

/// `feedback/progress-circle`: rings in three sizes.
fn progress_circle(_state: &GalleryState, k: &Kit) -> El {
    row()
        .gap(16.0)
        .center_y()
        .child(ProgressCircle::new(0.25).build(k))
        .child(ProgressCircle::new(0.6).size(32.0).label("60%").build(k))
        .child(
            ProgressCircle::new(1.0)
                .size(40.0)
                .value_text("100%")
                .build(k),
        )
}

/// `feedback/skeleton`: blocks, circles and text lines.
fn skeleton(_state: &GalleryState, k: &Kit) -> El {
    col()
        .gap(10.0)
        .items_start()
        .child(Skeleton::new().size(240.0, 80.0).build(k))
        .child(Skeleton::new().circle(36.0).build(k))
        .child(Skeleton::new().lines(3).build(k).w(240.0))
}

/// The `Feedback` group's scenes.
pub static SCENES: &[Scene] = &[
    Scene {
        id: "feedback/spinner",
        title: "Spinner",
        group: GroupId::Feedback,
        build: spinner,
    },
    Scene {
        id: "feedback/loader",
        title: "Loader",
        group: GroupId::Feedback,
        build: loader,
    },
    Scene {
        id: "feedback/progress",
        title: "Progress",
        group: GroupId::Feedback,
        build: progress,
    },
    Scene {
        id: "feedback/progress-circle",
        title: "ProgressCircle",
        group: GroupId::Feedback,
        build: progress_circle,
    },
    Scene {
        id: "feedback/skeleton",
        title: "Skeleton",
        group: GroupId::Feedback,
        build: skeleton,
    },
];
