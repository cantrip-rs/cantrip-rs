use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, target creature an opponent controls can't block this turn."
/// (CR 603.2, 601.2c, 509.1b). The target is chosen as the ability goes on the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::first_target_cant_block_this_turn,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, target creature an opponent controls can't block this turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::ARENA_ATHLETE
};
