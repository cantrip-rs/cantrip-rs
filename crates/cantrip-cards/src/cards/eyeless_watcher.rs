use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens." (CR 603.6a, 111.1, 702.114a devoid.)
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_eldrazi_scions::<2>,
        "When this creature enters, create two 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::EYELESS_WATCHER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
