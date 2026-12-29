use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{8}").and(TAP),
        effects::damage_first_target::<12>,
        "{8}, {T}: This artifact deals 12 damage to target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::TOWER_OF_CALAMITIES
};
