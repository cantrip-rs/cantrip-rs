use cantrip_api::*;
use cantrip_mechanics::{history, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {2} less to cast for each card you've cycled or discarded this turn." (CR 601.2f, 118.7a): counted as the total
/// cost is determined, from this turn's history. Cycling a card is discarding it (CR 702.29a), and `cards_discarded_this_turn` counts
/// the Discarded events of both. Generic mana only.
fn less_for_each_card_cycled_or_discarded(q: &dyn Query, _: ObjectId, caster: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(2 * history::cards_discarded_this_turn(q, caster))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggers::cycling(mana("{2}"), "Cycling {2} ({2}, Discard this card: Draw a card.)")],
    own_cost_changes: &[less_for_each_card_cycled_or_discarded],
    ..oracle::HOLLOW_ONE
};
