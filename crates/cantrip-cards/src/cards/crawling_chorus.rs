use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Toxic 1" (from the printed keyword). "When this creature dies, create a 1/1 colorless Phyrexian Mite artifact creature token
/// with toxic 1 and 'This token can't block.'" (CR 700.4, 603.10a, 111.1).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_DIES,
        tokens::create_phyrexian_mites::<1>,
        "When this creature dies, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\"",
    )],
    ..oracle::CRAWLING_CHORUS
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
