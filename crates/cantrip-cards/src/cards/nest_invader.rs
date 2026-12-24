use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 0/1 colorless Eldrazi Spawn creature token" (CR 603.6a, 111.1): the shared helper makes
/// one such token under this creature's controller (Glaring Fleshraker and Awakening Zone use it too).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_an_eldrazi_spawn,
        "When this creature enters, create a 0/1 colorless Eldrazi Spawn creature token. It has \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::NEST_INVADER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SPAWN];
