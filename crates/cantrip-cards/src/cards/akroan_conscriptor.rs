use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, gain control of another target creature until end of turn. Untap
/// that creature. It gains haste until end of turn." (CR 603.2, 601.2c, 613.1b, 702.10). The target is chosen as the ability goes on
/// the stack (CR 603.3d); nothing happens if it is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::gain_control_untap_haste_until_end_of_turn,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, gain control of another target creature until end of turn. Untap that creature. It gains haste until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE])],
    ..oracle::AKROAN_CONSCRIPTOR
};
