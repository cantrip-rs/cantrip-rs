use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{W}").and(TAP),
        effects::target_creature_gets::<2, 2>,
        "{W}, {T}: Target blocking creature gets +2/+2 until end of turn.",
    )
    .targets(&[targets::BLOCKING_CREATURE])],
    ..oracle::KITHKIN_SHIELDDARE
};
