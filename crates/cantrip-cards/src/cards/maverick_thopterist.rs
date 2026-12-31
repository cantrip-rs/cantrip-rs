use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// Improvise is a keyword from the content JSON. "When this creature enters, create two 1/1 colorless Thopter artifact creature
/// tokens with flying" (CR 111.1, 603.6a).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        |g, item| {
            tokens::create(g, item.controller, &tokens::THOPTER, 2)?;
            Ok(())
        },
        "When this creature enters, create two 1/1 colorless Thopter artifact creature tokens with flying.",
    )],
    ..oracle::MAVERICK_THOPTERIST
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
