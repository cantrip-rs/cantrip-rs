use cantrip_api::*;
use cantrip_mechanics::{history::put_into_graveyard_from_battlefield_this_turn, persist, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// Return to your hand all cards in your graveyard that were put there from the battlefield this turn.
fn return_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = put_into_graveyard_from_battlefield_this_turn(g, item.controller);
    g.return_to_hand(&cards);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, return_this_turn, "When this creature enters, return to your hand all cards in your graveyard that were put there from the battlefield this turn."),
        persist::trigger("Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)"),
    ],
    ..oracle::TWILIGHT_SHEPHERD
};
