use cantrip_api::*;
use cantrip_mechanics::{echo, effects, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{3}"), "Echo {3} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        ability(SACRIFICE_THIS, effects::damage_first_target::<1>, "Sacrifice this creature: It deals 1 damage to any target.").targets(&[targets::ANY]),
    ],
    ..oracle::TICKING_GNOMES
};
