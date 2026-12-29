use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Exile that card from your graveyard" (CR 400.7, 607.2a): only a card still there, exiled with this Bag for its last
/// ability.
fn exile_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(card) = item.subject
        && is_live(g, card)
        && g.obj(card).zone == Zone::graveyard(item.controller)
    {
        g.exile_with(&[card], g.linked(item), false);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_DISCARD, exile_it, "Whenever you discard a card, exile that card from your graveyard."),
        ability(cost("{2}").and(TAP), effects::loot, "{2}, {T}: Draw a card, then discard a card."),
        ability(
            cost("{4}").and(TAP).and(SACRIFICE_THIS),
            // The Bag was sacrificed as a cost, and the link outlives it (CR 113.7a, 607.2a).
            effects::return_exiled_to_hand,
            "{4}, {T}, Sacrifice this artifact: Return all cards exiled with this artifact to their owner's hand.",
        ),
    ],
    ..oracle::BAG_OF_HOLDING
};
