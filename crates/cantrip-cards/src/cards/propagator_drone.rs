use cantrip_api::*;
use cantrip_mechanics::{devoid, evolve, statics, tokens};
use cantrip_oracle as oracle;

/// "Creature tokens you control have evolve" (CR 613.1f, 702.100a): the granted ability is each token's own, so it compares with that
/// token and puts the counter on it.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[ability(
        cost("{3}{G}"),
        tokens::create_an_eldrazi_spawn,
        "{3}{G}: Create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_creature_tokens,
        statics::grant_delayed_ability,
        "Creature tokens you control have evolve. (They have \"Whenever a creature you control enters, if it has greater power or toughness than this token, put a +1/+1 counter on this token.\" They see this creature enter.)",
    )],
    delayed: &[evolve::EVOLVE],
    ..oracle::PROPAGATOR_DRONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
