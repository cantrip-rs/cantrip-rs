use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with toughness 4 or greater dies, draw a card." (CR 700.4, 603.10a): a creature as it last was on
/// the battlefield - its toughness and its controller then - and this creature among them, since it is a creature you control too.
/// The toughness is the one it had as it last was, so a creature shrunk below 4 before it died does not trigger (CR 608.2h).
fn creature_you_control_with_toughness_4_or_more_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, id| {
        q.chars(id).is(CardType::Creature) && q.chars(id).toughness.is_some_and(|toughness| toughness >= 4)
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_you_control_with_toughness_4_or_more_dies),
        effects::draw_a_card,
        "Whenever a creature you control with toughness 4 or greater dies, draw a card.",
    )],
    ..oracle::ULVENWALD_OBSERVER
};
