use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::other_attacking_creatures_get_until_end_of_turn::<1, 0>,
        "Whenever this creature attacks, other attacking creatures get +1/+0 until end of turn.",
    )],
    ..oracle::HONORED_CROP_CAPTAIN
};
