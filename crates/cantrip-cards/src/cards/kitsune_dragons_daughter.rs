use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_mechanics::{exchange, select, targets};
use cantrip_oracle as oracle;

/// "Two other target creatures": any creature on the battlefield but Kitsune itself.
fn other_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && t != Target::Object(asker.source)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_DEALS_COMBAT_DAMAGE_TO_PLAYER,
        exchange::may_exchange_control_of_two_targets,
        "Whenever Kitsune enters or deals combat damage to a player, you may exchange control of two other target creatures controlled by different players.",
    )
    .targets(&[target(other_creature).between(2, 2).together(select::CONTROLLED_BY_DIFFERENT_PLAYERS)])],
    ..oracle::KITSUNE_DRAGONS_DAUGHTER
};
