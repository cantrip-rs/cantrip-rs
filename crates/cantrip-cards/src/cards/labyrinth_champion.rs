use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, this creature deals 2 damage to any target." (CR 603.2, 601.2c).
/// The target is chosen as the ability goes on the stack (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::damage_first_target::<2>,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, this creature deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::LABYRINTH_CHAMPION
};
