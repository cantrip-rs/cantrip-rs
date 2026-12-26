use cantrip_api::*;
use cantrip_mechanics::{echo, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{R}"), "Echo {R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(triggers::THIS_DIES, effects::damage_first_target::<2>, "When this creature dies, it deals 2 damage to target player or planeswalker.")
            .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::ORCISH_HELLRAISER
};
