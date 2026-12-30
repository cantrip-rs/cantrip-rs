use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a permanent is turned face up" (CR 603.2, 708.7): any permanent, under any player's control, as it is turned face up.
/// Not `THIS_TURNED_FACE_UP`, which is this creature only, nor `permanent_you_control_turned_face_up`, which is your permanents only.
fn a_permanent_turned_face_up(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::TurnedFaceUp { .. } => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TURNED_FACE_UP, a_permanent_turned_face_up),
        effects::may_draw_a_card,
        "Whenever a permanent is turned face up, you may draw a card.",
    )],
    ..oracle::APHETTO_RUNECASTER
};
