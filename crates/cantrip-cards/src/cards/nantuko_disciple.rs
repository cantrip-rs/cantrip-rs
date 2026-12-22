use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// Target creature gets +2/+2 until end of turn (CR 608.2b, 611.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}").and(TAP),
        effects::target_creature_gets::<2, 2>,
        "{G}, {T}: Target creature gets +2/+2 until end of turn.",
    ).targets(&[targets::CREATURE])],
    ..oracle::NANTUKO_DISCIPLE
};
