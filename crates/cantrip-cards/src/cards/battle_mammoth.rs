use cantrip_api::*;
use cantrip_mechanics::{effects, foretell};
use cantrip_oracle as oracle;

/// A permanent its controller controls becomes the target of a spell or ability an opponent controls (CR 115.1, 603.2): any
/// permanent on the battlefield, not only a creature (the creature-only trigger is `triggers::YOUR_CREATURE_TARGETED_BY_AN_OPPONENT`).
fn permanent_you_control_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, .. }
            if q.state().opponents(me.controller).any(|p| p == *controller)
                && q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        foretell::ABILITY,
        triggered(
            when_asked(EventMask::BECAME_TARGET, permanent_you_control_targeted_by_an_opponent),
            effects::may_draw_a_card,
            "Whenever a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.",
        ),
    ],
    foretell: Some(mana("{2}{G}{G}")),
    ..oracle::BATTLE_MAMMOTH
};
