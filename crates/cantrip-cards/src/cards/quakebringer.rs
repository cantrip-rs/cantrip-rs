use cantrip_api::*;
use cantrip_mechanics::{effects, foretell, lands, statics, triggers};
use cantrip_oracle as oracle;

/// "This ability triggers only if Quakebringer is on the battlefield or if Quakebringer is in your graveyard and you control
/// a Giant" (CR 113.6b, 603.2): at your upkeep, from either zone; in the graveyard only with a Giant, read through the words
/// of the card's text (CR 612). It is no intervening "if" (CR 603.4): it is asked as it triggers alone.
fn your_upkeep_from_the_battlefield_or_with_a_giant(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::your_upkeep(q, me, event)?;
    let zone = q.obj(me.source).zone;
    (zone.is(ZoneKind::Battlefield) || (zone.is(ZoneKind::Graveyard) && statics::you_control_a::<{ lands::sub(Subtype::Giant) }>(q, me)))
        .then_some(fired)
}

pub static CARD: CardDef = CardDef {
    cant_gain_life: &[statics::opponents_cant_gain_life],
    foretell: Some(mana("{2}{R}{R}")),
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, your_upkeep_from_the_battlefield_or_with_a_giant),
            effects::damage_each_opponent_n::<2>,
            "At the beginning of your upkeep, Quakebringer deals 2 damage to each opponent. This ability triggers only if Quakebringer is on the battlefield or if Quakebringer is in your graveyard and you control a Giant.",
        )
        .functions_in(ZoneKinds::of(&[ZoneKind::Battlefield, ZoneKind::Graveyard])),
        foretell::ABILITY,
    ],
    ..oracle::QUAKEBRINGER
};
