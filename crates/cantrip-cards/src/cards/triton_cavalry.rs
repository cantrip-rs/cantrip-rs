use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, you may return target enchantment to its owner's hand." (CR 603.2,
/// 601.2c, 400.3). The enchantment target may be any enchantment, the controller's or an opponent's.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::may_return_first_target_to_hand,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, you may return target enchantment to its owner's hand.",
    )
    .targets(&[targets::ENCHANTMENT])],
    ..oracle::TRITON_CAVALRY
};
