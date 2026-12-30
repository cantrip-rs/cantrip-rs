use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{B}").and(SACRIFICE_THIS),
        effects::target_creature_gets::<-1, -1>,
        "{2}{B}, Sacrifice this creature: Target creature gets -1/-1 until end of turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::NIM_REPLICA
};
