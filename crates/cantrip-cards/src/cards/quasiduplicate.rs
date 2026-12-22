use cantrip_api::*;
use cantrip_mechanics::{copy, jump_start, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], copy::create_token_copy_of_target),
    exile_casts: &[jump_start::CAST],
    granted_replacements: &[jump_start::EXILED_AS_IT_LEAVES_THE_STACK],
    ..oracle::QUASIDUPLICATE
};
