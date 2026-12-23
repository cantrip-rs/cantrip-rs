use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "{1}{G}, Sacrifice this creature: Two target creatures each get +2/+2 until end of turn." (CR 611.2a, 701.21a)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{G}").and(SACRIFICE_THIS),
        effects::targets_get::<2, 2>,
        "{1}{G}, Sacrifice this creature: Two target creatures each get +2/+2 until end of turn.",
    )
    .targets(&[targets::CREATURE.between(2, 2)])],
    ..oracle::TWIGWALKER
};
