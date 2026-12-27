use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and 'This token can't
/// block.'" (CR 603.6a, 111.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_phyrexian_mites::<2>,
        "When this creature enters, create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\" (Players dealt combat damage by them also get a poison counter.)",
    )],
    ..oracle::BASILICA_SHEPHERD
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
