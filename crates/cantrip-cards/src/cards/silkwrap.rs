use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets};
use cantrip_oracle as oracle;

/// "When this enchantment enters, exile target creature with mana value 3 or less an opponent controls until this enchantment
/// leaves the battlefield." (CR 603.1, 610.3, 202.3): the target is chosen as the ability goes on the stack, judged again as it
/// resolves; if this enchantment has already left, nothing is exiled (CR 610.3b). Glass Casket prints the same exile.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this enchantment enters, exile target creature with mana value 3 or less an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS_WITH_MANA_VALUE_3_OR_LESS])],
    ..oracle::SILKWRAP
};
