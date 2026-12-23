use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::attacking_creatures_get_until_end_of_turn::<1, 1>,
        "Whenever Iroh attacks, attacking creatures get +1/+1 until end of turn.",
    )],
    ..oracle::IROH_FIREBENDING_INSTRUCTOR
};
