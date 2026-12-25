use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{exile_target_until_leaves_effect, targets};
use cantrip_oracle as oracle;

/// "Target creature or enchantment an opponent controls" (CR 115.1): the creature-or-enchantment filter, judged on the
/// battlefield, with the opponent limit that only this card prints.
fn creature_or_enchantment_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_or_enchantment(q, asker, t) && matches!(t, Target::Object(id) if q.controller(id) != asker.controller)
}

/// "When this enchantment enters, exile target creature or enchantment an opponent controls until this enchantment leaves
/// the battlefield." (CR 603.1, 610.3, 115.1): the target is chosen as the ability goes on the stack; if this enchantment
/// has already left when the ability resolves, nothing is exiled (CR 610.3b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        exile_target_until_leaves_effect,
        "When this enchantment enters, exile target creature or enchantment an opponent controls until this enchantment leaves the battlefield.",
    )
    .targets(&[target(creature_or_enchantment_an_opponent_controls)])],
    ..oracle::ISOLATION_ZONE
};
