use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Haste",
    ],
    abilities: &[
        echo!(cost("{2}{R}{R}"), "Echo {2}{R}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(THIS_ENTERS, effects::damage_first_target::<3>, "When this creature enters, it deals 3 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
    ],
    ..oracle::KELDON_CHAMPION
};
