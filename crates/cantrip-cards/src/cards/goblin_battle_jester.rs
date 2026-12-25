use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a red spell" (CR 603.2c): a spell that is red, however many colors it has, triggers it once.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, triggers::you_cast_a_spell_of_color::<{ Color::Red as u8 }>),
        effects::first_target_cant_block_this_turn,
        "Whenever you cast a red spell, target creature can't block this turn.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::GOBLIN_BATTLE_JESTER
};
