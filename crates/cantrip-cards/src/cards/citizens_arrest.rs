use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets};
use cantrip_oracle as oracle;

/// "When this enchantment enters, exile target creature or planeswalker an opponent controls until this enchantment leaves
/// the battlefield." (CR 603.1, 610.3, 115.1): the target is chosen as the ability goes on the stack; if this enchantment
/// has already left when the ability resolves, nothing is exiled (CR 610.3b). Ossification exiles the same kind of target.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this enchantment enters, exile target creature or planeswalker an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS])],
    ..oracle::CITIZENS_ARREST
};
