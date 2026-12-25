use cantrip_api::*;
use cantrip_mechanics::{effects, statics};
use cantrip_oracle as oracle;

/// "Whenever a permanent you control is turned face up" (CR 708.8, 603.2): the permanent that was turned face up, whoever turned it,
/// while its controller is this enchantment's controller. Only the turning up is checked, not what the permanent is; the
/// characteristics it has face up do not matter to the trigger, so it fires for any permanent that was face down.
fn a_permanent_you_control_turned_face_up(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::TurnedFaceUp { permanent, .. } if q.controller(permanent) == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::TURNED_FACE_UP, a_permanent_you_control_turned_face_up),
        |g, item| effects::draw(g, item, 1),
        "Whenever a permanent you control is turned face up, draw a card.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::face_down_creatures_you_control,
        statics::plus_pt::<0, 1>,
        "Face-down creatures you control get +0/+1.",
    )],
    ..oracle::SECRET_PLANS
};
