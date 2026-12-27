use cantrip_api::*;
use cantrip_mechanics::{effects, players::opponents_with_three_or_more_poison_counters};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast if an opponent has three or more poison counters" (CR 601.2f, 118.7): `player` is the one
/// casting it, and only generic mana is reduced.
fn cheaper_while_corrupted(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    if opponents_with_three_or_more_poison_counters(q, player).is_empty() { CostDelta::NONE } else { CostDelta::less(2) }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| effects::draw(g, item, 2)),
    own_cost_changes: &[cheaper_while_corrupted],
    ..oracle::DISTORTED_CURIOSITY
};
