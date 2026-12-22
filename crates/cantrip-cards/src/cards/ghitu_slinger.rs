use cantrip_api::*;
use cantrip_mechanics::echo;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        echo!(cost("{2}{R}"), "Echo {2}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"),
        triggered(THIS_ENTERS, effects::damage_first_target::<2>, "When this creature enters, it deals 2 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::GHITU_SLINGER
};
