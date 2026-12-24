use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create two 0/1 colorless Eldrazi Spawn creature tokens" (CR 111.1): both at once, as one event.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_eldrazi_spawns::<2>,
        "When this creature enters, create two 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::KOZILEKS_PREDATOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
