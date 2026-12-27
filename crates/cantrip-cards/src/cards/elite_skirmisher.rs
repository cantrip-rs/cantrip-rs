use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, you may tap target creature." (CR 603.2, 601.2c, 701.26a). The
/// "may" is asked as the ability resolves; the target is any creature (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::you_may_tap_targets,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, you may tap target creature.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::ELITE_SKIRMISHER
};
