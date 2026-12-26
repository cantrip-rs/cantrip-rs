use cantrip_api::*;
use cantrip_mechanics::{effects, hand, triggers};
use cantrip_oracle as oracle;

fn exile_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    hand::exile_hand_face_down(g, item, item.controller);
    Ok(())
}

/// "Return all cards you own exiled with this artifact to your hand, then draw a card" (CR 607.2a): a card another player owns, exiled
/// while they controlled the artifact, stays exiled (the ruling).
fn return_your_cards_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yours: Vec<ObjectId> = g.exiled_with(g.linked(item)).into_iter().filter(|&card| g.obj(card).owner == item.controller).collect();
    g.return_to_hand(&yours);
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_OPPONENTS_UPKEEP, exile_your_hand, "At the beginning of each opponent's upkeep, exile all cards from your hand face down."),
        triggered(
            triggers::YOUR_UPKEEP,
            return_your_cards_then_draw,
            "At the beginning of your upkeep, return all cards you own exiled with this artifact to your hand, then draw a card.",
        ),
    ],
    ..oracle::BOTTLED_CLOISTER
};
