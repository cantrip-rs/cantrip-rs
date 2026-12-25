use cantrip_api::*;
use cantrip_mechanics::{regenerate, targets};
use cantrip_oracle as oracle;

/// "Sacrifice an artifact: Regenerate this creature." (CR 701.19a, 118.3). The artifact may be the creature itself.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        sacrifice(1, targets::filters::artifact),
        regenerate::this_effect,
        "Sacrifice an artifact: Regenerate this creature.",
    )],
    ..oracle::RUSTED_SLASHER
};
