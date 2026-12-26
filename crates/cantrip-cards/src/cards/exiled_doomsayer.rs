use cantrip_api::*;
use cantrip_oracle as oracle;

/// "All morph costs cost {2} more" (CR 702.37b, 702.37e, 601.2f): the cost of turning a permanent face up for its morph or megamorph
/// cost, whoever pays it. A disguise cost and a manifested card's mana cost are no morph costs, and neither is the {3} a card is cast
/// face down for (the card's own reminder).
fn morph_costs_cost_two_more(q: &dyn Query, _: ObjectId, _: PlayerId, costed: Costed, _: &[Target]) -> CostDelta {
    match costed {
        Costed::SpecialAction(_, ability) if q.card_table().turn_up(ability) == Some(TurnUp::Morph) => CostDelta::more(2),
        _ => CostDelta::NONE,
    }
}

pub static CARD: CardDef = CardDef { cost_changes: &[morph_costs_cost_two_more], ..oracle::EXILED_DOOMSAYER };
