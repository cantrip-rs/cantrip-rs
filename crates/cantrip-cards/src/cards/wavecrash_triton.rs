use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// Heroic: "Whenever you cast a spell that targets this creature, tap target creature an opponent controls. That creature doesn't
/// untap during its controller's next untap step." (CR 603.2, 601.2c, 701.26a, 502.3). A creature already
/// tapped is held too.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        effects::tap_and_keep_tapped,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, tap target creature an opponent controls. That creature doesn't untap during its controller's next untap step.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::WAVECRASH_TRITON
};
