use cantrip_api::*;
use cantrip_mechanics::triggers::{THIS_ENTERS, ward};
use cantrip_mechanics::{exile_target_until_leaves_effect, targets};
use cantrip_oracle as oracle;

/// "Ward {3}" (CR 702.21a): "Whenever this enchantment becomes the target of a spell or ability an opponent controls, counter it
/// unless that player pays {3}." Ancient Adamantoise and Burly Breaker print it with the same {3}.
///
/// "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the
/// battlefield." (CR 603.1, 610.3, 115.1): the target is chosen as the ability goes on the stack; if this enchantment has
/// already left when it resolves, nothing is exiled (CR 610.3b). Banishing Light exiles the same kind of target.
pub static CARD: CardDef = CardDef {
    abilities: &[
        ward::<3>("Ward {3} (Whenever this enchantment becomes the target of a spell or ability an opponent controls, counter it unless that player pays {3}.)"),
        triggered(
            THIS_ENTERS,
            exile_target_until_leaves_effect,
            "When this enchantment enters, exile target nonland permanent an opponent controls until this enchantment leaves the battlefield.",
        )
        .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::SEAL_FROM_EXISTENCE
};
