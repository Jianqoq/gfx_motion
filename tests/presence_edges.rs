use gfx_motion::presence::*;
#[test]
fn a_completion_from_the_first_exit_cannot_finish_a_second_exit_after_reopen() {
    let mut presence = Presence::new(PresenceMode::Sync);
    let first = presence.reconcile(["dialog"]).unwrap()[0].generation;
    presence.reconcile([]).unwrap();
    presence.reconcile(["dialog"]).unwrap();
    presence.reconcile([]).unwrap();
    assert!(!presence.complete(&"dialog", first));
    assert_eq!(presence.children().len(), 1);
}
#[test]
fn exiting_children_keep_their_original_painter_positions_during_reorder() {
    let mut presence = Presence::new(PresenceMode::Sync);
    presence.reconcile([1, 2, 3]).unwrap();
    presence.reconcile([3, 1]).unwrap();
    assert_eq!(
        presence
            .children()
            .iter()
            .map(|child| child.key)
            .collect::<Vec<_>>(),
        [3, 2, 1]
    );
}
