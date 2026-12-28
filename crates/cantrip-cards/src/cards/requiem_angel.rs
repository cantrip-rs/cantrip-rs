use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another non-Spirit creature you control dies" (CR 700.4, 603.10a, 612): a creature other than this one that was
/// no Spirit as it last was on the battlefield, under the controller it last had.
fn another_non_spirit_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| {
        let chars = q.chars(old);
        chars.is(CardType::Creature) && !chars.has_subtype(q.words(me.source).subtype(Subtype::Spirit))
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

// Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_non_spirit_creature_you_control_dies),
        tokens::create_a_white_flying_spirit,
        "Whenever another non-Spirit creature you control dies, create a 1/1 white Spirit creature token with flying.",
    )],
    ..oracle::REQUIEM_ANGEL
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
