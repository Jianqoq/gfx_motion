use gfx_motion::{Error, Keyframes, PlaybackOptions, Repeat, Runtime};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[test]
fn complete_in_negative_direction_publishes_a_terminal_sample_and_completion() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let done = Rc::new(Cell::new(0));
    let complete = done.clone();
    let handle = runtime
        .register(
            &scope,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            Default::default(),
            |_, _| Ok(()),
            Some(Box::new(move || complete.set(complete.get() + 1))),
        )
        .unwrap();
    handle.set_speed(-1.0).unwrap();
    handle.complete().unwrap();
    runtime.update(0.0).unwrap();
    assert_eq!(handle.current().unwrap().value, 0.0);
    assert!(handle.current().unwrap().done);
    assert_eq!(done.get(), 1);
    runtime.update(1.0).unwrap();
    assert_eq!(done.get(), 1);
}

#[test]
fn resolved_phase_tracks_seek_boundaries_pause_and_repeat_definition() {
    for repeat_type in [Repeat::Loop, Repeat::Reverse, Repeat::Mirror] {
        let mut runtime = Runtime::new();
        let scope = runtime.scope();
        let phases = Rc::new(RefCell::new(Vec::new()));
        let output = phases.clone();
        let handle = runtime
            .register_with_phase(
                &scope,
                Keyframes::new([0.0, 1.0], 100.0).unwrap(),
                PlaybackOptions {
                    repeat: Some(1),
                    repeat_type,
                    ..Default::default()
                },
                move |_, _, phase| {
                    output.borrow_mut().push(phase);
                    Ok(())
                },
                None,
            )
            .unwrap();
        handle.pause().unwrap();
        for (time, iteration) in [(100.0, 0), (125.0, 1), (0.0, 0), (200.0, 1)] {
            handle.seek(time).unwrap();
            runtime.update(0.0).unwrap();
            let phase = *phases.borrow().last().unwrap();
            assert_eq!(phase.iteration, iteration);
            assert_eq!(
                phase.mirrored,
                iteration == 1 && repeat_type == Repeat::Mirror
            );
        }
        handle.set_speed(-1.0).unwrap();
        handle.play().unwrap();
        runtime.update(10.0).unwrap();
        // Negative playback speed does not switch generator definitions.
        assert_eq!(
            phases.borrow().last().unwrap().mirrored,
            repeat_type == Repeat::Mirror
        );
    }
}

#[test]
fn rejected_terminal_output_retries_its_original_phase_before_completion() {
    let mut runtime = Runtime::new();
    let scope = runtime.scope();
    let reject = Rc::new(Cell::new(true));
    let failure = reject.clone();
    let done = Rc::new(Cell::new(0));
    let completed = done.clone();
    let phases = Rc::new(RefCell::new(Vec::new()));
    let output = phases.clone();
    runtime
        .register_with_phase(
            &scope,
            Keyframes::new([0.0, 1.0], 100.0).unwrap(),
            PlaybackOptions {
                repeat: Some(1),
                repeat_type: Repeat::Mirror,
                ..Default::default()
            },
            move |sample, _, phase| {
                output.borrow_mut().push((sample, phase));
                if failure.get() {
                    Err(Error::OutputRejected)
                } else {
                    Ok(())
                }
            },
            Some(Box::new(move || completed.set(completed.get() + 1))),
        )
        .unwrap();
    assert_eq!(runtime.update(200.0), Err(Error::OutputRejected));
    assert_eq!(done.get(), 0);
    reject.set(false);
    runtime.update(500.0).unwrap();
    assert_eq!(phases.borrow()[0], phases.borrow()[1]);
    assert!(phases.borrow()[1].1.mirrored);
    assert_eq!(done.get(), 1);
    runtime.update(1000.0).unwrap();
    assert_eq!(phases.borrow().len(), 2);
}
