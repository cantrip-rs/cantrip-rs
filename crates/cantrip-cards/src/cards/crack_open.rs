use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_OR_ENCHANTMENT], effects::destroy_first_target_and_create_a_treasure),
    ..oracle::CRACK_OPEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
