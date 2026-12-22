use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, unearth};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::creatures_you_control_get::<1, 0>, "When this creature enters, creatures you control get +1/+0 until end of turn."),
        unearth::ability(mana("{2}{R}"), "Unearth {2}{R}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::SCOURGE_DEVIL
};
