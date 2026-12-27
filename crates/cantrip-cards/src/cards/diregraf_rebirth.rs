use cantrip_api::*;
use cantrip_mechanics::{effects, flashback, history, targets};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each creature that died this turn." (CR 601.2f, 700.4): any player's, tokens too, and only
/// the generic mana of the cost, the flashback cost's as well (CR 118.7a).
fn less_for_each_creature_that_died(q: &dyn Query, _: ObjectId, _: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(history::creatures_died_this_turn(q, None) as u32)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], effects::return_targets_to_battlefield),
    ways: &[flashback::way(cost("{5}{B}{G}"), "Flashback {5}{B}{G}")],
    own_cost_changes: &[less_for_each_creature_that_died],
    ..oracle::DIREGRAF_REBIRTH
};
