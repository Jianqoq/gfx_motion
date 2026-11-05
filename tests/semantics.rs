use gfx_motion::{
    interpolate::{Color, Interpolator},
    layout::*,
    presence::*,
    variants::*,
    *,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} != {b}");
}
fn linear() -> Keyframes {
    Keyframes::new([0.0, 100.0], 100.0)
        .unwrap()
        .easing(Ease::Linear)
        .unwrap()
}

#[test]
fn easing_circular_is_the_circle_arc_and_preserves_endpoints() {
    close(
        Ease::CircIn.sample(0.5).unwrap(),
        1.0 - (1.0 - 0.25f64).sqrt(),
    );
    for ease in [
        Ease::EaseIn,
        Ease::EaseOut,
        Ease::EaseInOut,
        Ease::CircIn,
        Ease::CircOut,
        Ease::BackIn,
        Ease::BackOut,
        Ease::Anticipate,
    ] {
        close(ease.sample(0.0).unwrap(), 0.0);
        close(ease.sample(1.0).unwrap(), 1.0);
    }
    assert!(
        Ease::Steps {
            count: 0,
            start: false
        }
        .sample(0.5)
        .is_err()
    );
    assert!(Ease::Linear.sample(f64::NAN).is_err());
}

#[test]
fn keyframes_support_duplicate_offsets_segment_easing_and_zero_duration() {
    let track = Keyframes::new([0.0, 10.0, 20.0, 30.0], 100.0)
        .unwrap()
        .times([0.0, 0.5, 0.5, 1.0])
        .unwrap()
        .easing(Ease::Linear)
        .unwrap();
    close(track.sample(50.0).unwrap().value, 20.0);
    close(track.sample(75.0).unwrap().value, 25.0);
    assert!(track.sample(100.0).unwrap().done);
    assert_eq!(
        Keyframes::new([1.0, 2.0], 0.0)
            .unwrap()
            .sample(0.0)
            .unwrap()
            .value,
        2.0
    );
    assert!(Keyframes::new([f64::NAN, 0.0], 10.0).is_err());
    assert!(
        Keyframes::new([0.0, 1.0], 10.0)
            .unwrap()
            .times([0.8, 0.2])
            .is_err()
    );
}

#[test]
fn physics_retarget_preserves_position_velocity_and_time_springs_ignore_velocity() {
    let options = SpringOptions::default().stiffness(260.0).damping(24.0);
    let spring = Spring::new(0.0, 100.0, options).unwrap();
    let sample = spring.sample(80.0);
    let mut reversed = spring.clone();
    reversed
        .retarget(sample.value, 0.0, sample.velocity)
        .unwrap();
    close(reversed.sample(0.0).value, sample.value);
    close(reversed.sample(0.0).velocity, sample.velocity);
    let slow = Spring::new(
        0.0,
        1.0,
        SpringOptions::default().duration(800.0).velocity(-1000.0),
    )
    .unwrap();
    let fast = Spring::new(
        0.0,
        1.0,
        SpringOptions::default().duration(800.0).velocity(1000.0),
    )
    .unwrap();
    close(slow.sample(100.0).value, fast.sample(100.0).value);
    assert!(slow.sample(800.0).done);
}

#[test]
fn invalid_physics_falls_back_before_selecting_duration_and_undamped_never_settles() {
    let bad = Spring::new(
        0.0,
        100.0,
        SpringOptions::default()
            .stiffness(f64::NAN)
            .damping(-1.0)
            .mass(0.0)
            .duration(400.0),
    )
    .unwrap();
    let valid = Spring::new(0.0, 100.0, SpringOptions::default().duration(400.0)).unwrap();
    close(bad.sample(100.0).value, valid.sample(100.0).value);
    assert!(
        Generator::from(Spring::new(0.0, 100.0, SpringOptions::default().damping(0.0)).unwrap())
            .duration()
            .unwrap()
            .is_infinite()
    );
}

#[test]
fn inertia_starts_exactly_and_modifies_target_without_moving_origin() {
    let mut inertia = Inertia::new(
        0.1,
        InertiaOptions {
            velocity: 100.0,
            modify_target: Some(|_| 50.0),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(inertia.sample(0.0).value, 0.1);
    assert_eq!(inertia.sample(10_000.0).value, 50.0);
    assert!(
        Inertia::new(
            0.0,
            InertiaOptions {
                time_constant: 0.0,
                ..Default::default()
            }
        )
        .is_err()
    );
    assert!(
        Inertia::new(
            0.0,
            InertiaOptions {
                rest_speed: Some(f64::NAN),
                ..Default::default()
            }
        )
        .is_err()
    );
}

#[test]
fn clock_controls_preserve_time_and_speed_and_stop_is_terminal() {
    let mut playback = Playback::new(linear(), PlaybackOptions::default()).unwrap();
    playback.play(1000.0).unwrap();
    close(playback.tick(1025.0).unwrap().value, 25.0);
    playback.pause(1025.0).unwrap();
    close(playback.tick(1100.0).unwrap().value, 25.0);
    playback.play(1100.0).unwrap();
    playback.set_speed(2.0, 1100.0).unwrap();
    close(playback.tick(1110.0).unwrap().value, 45.0);
    playback.set_speed(-1.0, 1110.0).unwrap();
    close(playback.tick(1120.0).unwrap().value, 35.0);
    playback.stop(1120.0).unwrap();
    playback.play(1200.0).unwrap();
    assert_eq!(playback.state(), PlaybackState::Stopped);
    assert!(playback.tick(100.0).is_err());
}

#[test]
fn delays_repeats_boundary_hold_reverse_mirror_and_long_frame_catchup() {
    for mode in [Repeat::Loop, Repeat::Reverse, Repeat::Mirror] {
        let options = PlaybackOptions {
            repeat: Some(2),
            repeat_delay: 20.0,
            repeat_type: mode,
            ..Default::default()
        };
        let mut playback = Playback::new(linear(), options).unwrap();
        close(playback.sample_at(-1.0).unwrap().value, 0.0);
        close(playback.sample_at(110.0).unwrap().value, 100.0);
        close(playback.sample_at(120.0).unwrap().value, 100.0);
        close(
            playback.sample_at(145.0).unwrap().value,
            if mode == Repeat::Loop { 25.0 } else { 75.0 },
        );
        assert!(!playback.sample_at(339.0).unwrap().done);
        assert!(playback.sample_at(340.0).unwrap().done);
        close(playback.sample_at(10_000.0).unwrap().value, 100.0);
    }
    let mut zero = Playback::new(
        Keyframes::new([0.0, 1.0], 0.0).unwrap(),
        PlaybackOptions {
            delay: 100.0,
            ..Default::default()
        },
    )
    .unwrap();
    zero.play(0.0).unwrap();
    assert!(!zero.tick(99.0).unwrap().done);
    assert!(zero.tick(100.0).unwrap().done);
}

#[test]
fn value_velocity_tracks_frames_and_subscriptions_can_cancel_during_dispatch() {
    let value = MotionValue::new(0.0).unwrap();
    value.set(10.0, 10.0).unwrap();
    value.set(20.0, 10.0).unwrap();
    close(value.velocity(10.0), 2000.0);
    close(value.velocity(41.0), 0.0);
    value.jump(30.0, 42.0).unwrap();
    close(value.velocity(42.0), 0.0);
    let second = Rc::new(RefCell::new(None));
    let cancel = second.clone();
    let _first = value
        .subscribe(move |_| {
            cancel.borrow_mut().take();
        })
        .unwrap();
    let calls = Rc::new(Cell::new(0));
    let seen = calls.clone();
    *second.borrow_mut() = Some(value.subscribe(move |_| seen.set(seen.get() + 1)).unwrap());
    value.set(31.0, 43.0).unwrap();
    assert_eq!(calls.get(), 0);
    value.destroy();
    assert!(value.set(0.0, 44.0).is_err());
}

#[test]
fn runtime_handles_are_weak_scope_owned_and_callback_commands_wait_one_frame() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let value = MotionValue::new(0.0).unwrap();
    let handle = runtime
        .animate(&scope, &value, linear(), Default::default())
        .unwrap();
    runtime.update(25.0).unwrap();
    close(value.get(), 25.0);
    handle.pause().unwrap();
    runtime.update(25.0).unwrap();
    assert!(!runtime.has_running());
    handle.play().unwrap();
    runtime.update(50.0).unwrap();
    assert!(runtime.has_running());
    scope.retire();
    assert!(!handle.is_alive());
    assert!(handle.play().is_err());
    runtime.update(60.0).unwrap();
    close(value.get(), 25.0);
    assert_eq!(runtime.task_count(), 0);
    let foreign = Runtime::new().scope();
    assert!(
        runtime
            .animate(&foreign, &value, linear(), Default::default())
            .is_err()
    );
}

#[test]
fn runtime_completes_after_all_outputs_and_retires_before_later_callbacks() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let events = Rc::new(RefCell::new(Vec::new()));
    for n in 0..2 {
        let (output, completed) = (events.clone(), events.clone());
        runtime
            .register(
                &scope,
                linear(),
                Default::default(),
                move |_, _| {
                    output.borrow_mut().push(n);
                    Ok(())
                },
                Some(Box::new(move || completed.borrow_mut().push(n + 2))),
            )
            .unwrap();
    }
    runtime.update(100.0).unwrap();
    assert_eq!(*events.borrow(), [0, 1, 2, 3]);
    assert!(!runtime.has_running());
    runtime.update(200.0).unwrap();
    assert_eq!(events.borrow().len(), 4);
}

#[test]
fn interpolate_reversed_ranges_and_motion_color_space() {
    close(
        Interpolator::new([100.0, 0.0], [0.0, 1.0])
            .unwrap()
            .sample(25.0)
            .unwrap(),
        0.75,
    );
    let black = Color {
        red: 0.0,
        green: 0.0,
        blue: 0.0,
        alpha: 0.0,
    };
    let white = Color {
        red: 255.0,
        green: 255.0,
        blue: 255.0,
        alpha: 1.0,
    };
    close(black.mix(white, 0.5).unwrap().red, 255.0 * 0.5f64.sqrt());
}

#[test]
fn variants_restore_each_property_from_the_next_active_priority() {
    let mut state = VariantState::new(visual().x(0.0).opacity(1.0)).unwrap();
    state
        .set(AnimationType::Hover, true, visual().x(10.0))
        .unwrap();
    state
        .set(AnimationType::Tap, true, visual().opacity(0.5))
        .unwrap();
    close(state.resolve().get(Property::X), 10.0);
    close(state.resolve().get(Property::Opacity), 0.5);
    state
        .set(AnimationType::Exit, true, visual().x(-10.0))
        .unwrap();
    close(state.resolve().get(Property::X), -10.0);
    state.activate(AnimationType::Exit, false);
    state.activate(AnimationType::Hover, false);
    close(state.resolve().get(Property::X), 0.0);
}

#[test]
fn presence_reopen_and_late_completions_cannot_remove_replacement_children() {
    let mut presence = Presence::new(PresenceMode::Wait);
    let generation = presence.reconcile([1]).unwrap()[0].generation;
    assert!(!presence.reconcile([2]).unwrap()[0].present);
    assert!(presence.complete(&1, generation));
    assert_eq!(presence.children()[0].key, 2);
    let generation = presence.children()[0].generation;
    presence.reconcile([]).unwrap();
    presence.reconcile([2]).unwrap();
    assert!(!presence.complete(&2, generation));
    assert!(presence.children()[0].present);
    assert!(presence.reconcile([1, 2]).is_err());
    let mut sync = Presence::new(PresenceMode::Sync);
    assert!(sync.reconcile([1, 1]).is_err());
}

#[test]
fn layout_projection_maps_final_layout_to_old_pixels_and_restores_identity() {
    let old = Box2 {
        x: Axis {
            min: 10.0,
            max: 110.0,
        },
        y: Axis {
            min: 20.0,
            max: 70.0,
        },
    };
    let new = Box2 {
        x: Axis {
            min: 100.0,
            max: 300.0,
        },
        y: Axis {
            min: 0.0,
            max: 100.0,
        },
    };
    let projection = Projection::between(new, old, false).unwrap();
    assert_eq!(projection.apply(new), old);
    assert_eq!(projection.at(1.0).apply(new), new);
    let position = Projection::between(new, old, true).unwrap().apply(new);
    close(position.x.min, old.x.min);
    close(position.x.length(), new.x.length());
    close(scroll_progress(0.0, 0.0).unwrap(), 1.0);
}
