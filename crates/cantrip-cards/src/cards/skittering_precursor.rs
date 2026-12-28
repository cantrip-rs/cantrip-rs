use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// Devoid is colorless (CR 702.114a); menace is a core keyword of the card's JSON, with no code here.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::you_sacrifice_a_nontoken_permanent),
        tokens::create_an_eldrazi_spawn,
        "Whenever you sacrifice a nontoken permanent, create a 0/1 colorless Eldrazi Spawn creature token with \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::SKITTERING_PRECURSOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
