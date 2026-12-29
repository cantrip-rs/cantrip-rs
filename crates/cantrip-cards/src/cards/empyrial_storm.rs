use cantrip_api::*;
use cantrip_mechanics::{commander, tokens, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_a_white_flying_angel),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        commander::copy_this_spell_for_each_time_cast::<false>,
        "When you cast this spell, copy it for each time you've cast your commander from the command zone this game.",
    )],
    ..oracle::EMPYRIAL_STORM
};
pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_ANGEL];
