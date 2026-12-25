use cantrip_api::*;
use cantrip_mechanics::{exchange, targets, triggers};
use cantrip_oracle as oracle;

/// "Target permanent you neither own nor control".
fn permanent_you_neither_own_nor_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).owner != asker.controller && q.controller(id) != asker.controller)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        exchange::may_exchange_control_of_this_and_target,
        "At the beginning of your upkeep, you may exchange control of this enchantment and target permanent you neither own nor control.",
    )
    .targets(&[target(permanent_you_neither_own_nor_control)])],
    ..oracle::CONJURED_CURRENCY
};
