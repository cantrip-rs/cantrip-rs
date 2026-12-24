use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::ENCHANTMENT_SPELL_YOU_CAST,
        tokens::create_a_white_flying_angel,
        "Whenever you cast an enchantment spell, create a 4/4 white Angel creature token with flying.",
    )],
    ..oracle::SIGIL_OF_THE_EMPTY_THRONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
