use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_oracle as oracle;

/// "Whenever a permanent is turned face up" (CR 708.8, 603.2): any permanent, whoever controls it and whatever turns it up.
/// Nothing about the permanent is chosen, so the trigger has no subject.
fn a_permanent_is_turned_face_up(_: &dyn Query, _me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::TurnedFaceUp { .. } => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, a_permanent_is_turned_face_up),
        plus_one_counter_on_this,
        "Whenever a permanent is turned face up, put a +1/+1 counter on this creature.",
    )],
    ..oracle::AVEN_FARSEER
};
