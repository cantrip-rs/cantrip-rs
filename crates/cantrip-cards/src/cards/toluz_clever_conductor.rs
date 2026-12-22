use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::{THIS_DIES, THIS_ENTERS, YOU_DISCARD};
use cantrip_oracle as oracle;

/// "Whenever you discard one or more cards, exile them from your graveyard": the batch's cards still in your graveyard, exiled
/// linked to Toluz (CR 607.2a), so that its death can find them.
fn exile_them_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let in_graveyard: Vec<ObjectId> = g.state().graveyard_cards(item.controller).collect();
    let cards: Vec<ObjectId> = g.event_objects(item).iter().copied().filter(|c| in_graveyard.contains(c)).collect();
    let by = g.linked(item);
    g.exile_with(&cards, by, false);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            effects::this_connives,
            "When Toluz enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)",
        ),
        triggered(YOU_DISCARD, exile_them_from_your_graveyard, "Whenever you discard one or more cards, exile them from your graveyard.")
            .once_per_batch(),
        triggered(THIS_DIES, effects::return_exiled_to_hand, "When Toluz dies, put the cards exiled with it into their owner's hand."),
    ],
    ..oracle::TOLUZ_CLEVER_CONDUCTOR
};
