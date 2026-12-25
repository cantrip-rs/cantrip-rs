use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature or planeswalker you control becomes the target of a spell or ability an opponent controls" (CR 115.1,
/// 603.2c): as `triggers::your_creature_targeted_by_an_opponent`, but a planeswalker you control counts too, since the shared
/// one takes only creatures. Each such permanent is its own event, so a spell naming two triggers it twice.
fn your_creature_or_planeswalker_targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(t), controller, .. }
            if q.state().opponents(me.controller).any(|p| p == *controller)
                && q.is_on_battlefield(*t)
                && q.controller(*t) == me.controller
                && (q.chars(*t).is(CardType::Creature) || q.chars(*t).is(CardType::Planeswalker)) =>
        {
            Fired::about(Target::Object(*t))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            effects::target_creature_gains_indestructible,
            "Whenever this creature attacks, another target attacking creature you control gains indestructible until end of turn.",
        )
        .targets(&[targets::ANOTHER_ATTACKING_CREATURE_YOU_CONTROL]),
        triggered(
            when_asked(EventMask::BECAME_TARGET, your_creature_or_planeswalker_targeted_by_an_opponent),
            effects::may_draw_a_card,
            "Whenever a creature or planeswalker you control becomes the target of a spell or ability an opponent controls, you may draw a card.",
        ),
    ],
    ..oracle::FEY_STEED
};
