use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], tokens::destroy_first_target_then_investigate),
    ..oracle::ROOT_OUT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
