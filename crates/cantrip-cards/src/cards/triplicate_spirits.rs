use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create three 1/1 white Spirit creature tokens with flying." (CR 111.1): Lingering Souls' helper at three.
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_white_flying_spirits::<3>),
    ..oracle::TRIPLICATE_SPIRITS
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
