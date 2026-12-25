use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each different mana value among cards in your graveyard" (CR 601.2f, 118.7a, 202.3):
/// counted as the cost is determined, each mana value once however many cards have it, a card's {X} in a graveyard being 0
/// (CR 202.3e). Only the cost of casting it; its mana value stays 5.
fn less_per_different_mana_value_in_your_graveyard(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let mut values: Vec<u32> = q.state().graveyard_cards(player).map(|id| q.mana_value(id)).collect();
    values.sort_unstable();
    values.dedup();
    CostDelta::less(values.len() as u32)
}

/// "You may cast it from your graveyard" (CR 601.2, 608.2g, 118.9): the discarded card, cast now as this trigger resolves for all its
/// costs (the ruling: "You may cast the spell immediately. You must pay all costs"), or not at all: no permission is left for later in
/// the turn. Asked only while the card is still in its controller's graveyard, a card that has left being a new object (CR 400.7), and
/// can be cast.
fn may_cast_it_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let discarded = item.subject.object();
    let cards: Vec<ObjectId> = g.state().graveyard_cards(you).filter(|&card| Some(card) == discarded).collect();
    choose::cast_up_to_among(g, you, item.object, Purpose::Cast, &cards, 1, CastTerms::default(), |_, _, _| true)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_per_different_mana_value_in_your_graveyard],
    abilities: &[triggered(
        triggers::YOU_DISCARD_A_NONLAND_CARD,
        may_cast_it_from_your_graveyard,
        "Whenever you discard a nonland card, you may cast it from your graveyard.",
    )],
    ..oracle::OSKAR_RUBBISH_RECLAIMER
};
