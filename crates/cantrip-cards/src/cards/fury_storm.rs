use cantrip_api::*;
use cantrip_mechanics::{commander, copy, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::INSTANT_OR_SORCERY_SPELL], copy::copy_target_spell),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        commander::copy_this_spell_for_each_time_cast::<true>,
        "When you cast this spell, copy it for each time you've cast your commander from the command zone this game. You may choose new targets for the copies.",
    )],
    ..oracle::FURY_STORM
};
