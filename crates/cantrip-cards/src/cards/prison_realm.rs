use cantrip_api::*;
use cantrip_mechanics::{effects, exile_target_until_leaves_effect, targets, triggers};
use cantrip_oracle as oracle;

/// Two triggers on the enchantment entering (CR 603.1), one per sentence, so the scry still happens when the exile has no
/// legal target left on resolution. The exile lasts until this enchantment leaves (CR 610.3); if it has already left, nothing
/// is exiled (CR 610.3b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            exile_target_until_leaves_effect,
            "When this enchantment enters, exile target creature or planeswalker an opponent controls until this enchantment leaves the battlefield.",
        )
        .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS]),
        triggered(triggers::THIS_ENTERS, effects::scry_one, "When this enchantment enters, scry 1."),
    ],
    ..oracle::PRISON_REALM
};
