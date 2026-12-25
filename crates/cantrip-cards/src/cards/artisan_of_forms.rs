use cantrip_api::*;
use cantrip_mechanics::{copy, targets, triggers};
use cantrip_oracle as oracle;

/// Any creature is a target, this one too. The ability triggers on the cast, so the copy is made before the spell that targeted this
/// creature resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        copy::may_become_a_copy_that_keeps_this_ability,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, you may have this creature become a copy of target creature, except it has this ability.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ARTISAN_OF_FORMS
};
