use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        ability(
        TAP,
        effects::damage_first_target::<1>,
        "{T}: This creature deals 1 damage to any target.",
    )
    .targets(&[targets::ANY]),
    ],
    ..oracle::THORNWIND_FAERIES
};
