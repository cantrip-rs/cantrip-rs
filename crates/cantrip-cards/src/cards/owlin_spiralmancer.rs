use cantrip_api::*;
use cantrip_mechanics::{copy, triggers};
use cantrip_oracle as oracle;

/// Flying and vigilance are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_SPELL_WITH_X,
        copy::may_copy_the_cast_spell,
        "Whenever you cast your first spell with {X} in its mana cost each turn, you may copy it. You may choose new targets for the copy.",
    )],
    ..oracle::OWLIN_SPIRALMANCER
};
