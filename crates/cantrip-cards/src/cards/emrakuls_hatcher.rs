use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create three 0/1 colorless Eldrazi Spawn creature tokens" (CR 111.1): all three at once, as one event (CR 603.6a for the
/// enters trigger that makes them).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_eldrazi_spawns::<3>,
        "When this creature enters, create three 0/1 colorless Eldrazi Spawn creature tokens. They have \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::EMRAKULS_HATCHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
