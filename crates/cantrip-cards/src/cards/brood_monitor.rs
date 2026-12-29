use cantrip_api::*;
use cantrip_mechanics::{devoid, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create three 1/1 colorless Eldrazi Scion creature tokens. They have "Sacrifice this token: Add {C}."" (CR
/// 111.1): all three are made at once, as one event.
pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_eldrazi_scions::<3>,
        "When this creature enters, create three 1/1 colorless Eldrazi Scion creature tokens. They have \"Sacrifice this token: Add {C}.\"",
    )],
    ..oracle::BROOD_MONITOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];
