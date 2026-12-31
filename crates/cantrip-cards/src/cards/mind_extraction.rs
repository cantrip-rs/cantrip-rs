use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Target player reveals their hand and discards all cards of each of the sacrificed creature's colors." (CR 105.2, 608.2h,
/// 701.9): the colors of the creature paid as the additional cost, as it last existed (a copy reads the original spell's). The
/// whole hand is revealed even if the creature was colorless, when nothing is discarded.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let creature = g.history().spell_cost_objects(item.object, CostOrigin::PrintedAdditional, CostPart(0)).next();
    let colors = creature.map_or(ColorSet::NONE, |c| g.chars(c).colors);
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    let matching: Vec<ObjectId> = hand.into_iter().filter(|&card| colors.intersects(g.chars(card).colors)).collect();
    g.discard_revealed(&matching);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], effect),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::MIND_EXTRACTION
};
