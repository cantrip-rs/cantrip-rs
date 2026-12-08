use cantrip_api::*;
use cantrip_mechanics::{effects, same_name, top_of_library};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("TaintedPactKeep", "put it into your hand?", "Put the exiled card into your hand and stop", "Put into hand", "Exile another").no_default();

/// "Exile the top card of your library. You may put that card into your hand unless it has the same name as another card
/// exiled this way. Repeat this process until you put a card into your hand or you exile two cards with the same name,
/// whichever comes first." Each pass is its own exile (CR 701.13), seen before it is decided; the cards exiled this way are
/// the objects this resolution exiled (new objects, CR 400.7), compared by name (CR 201.2). A card with the name of an
/// earlier one cannot be taken and ends the process; an empty library ends it too, as there is nothing left to exile.
fn exile_and_take(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut exiled: Vec<ObjectId> = Vec::new();
    while let Some(&top) = top_of_library(g, you, 1).first() {
        let card = g.exile(top);
        if exiled.iter().any(|&other| same_name(g, card, other)) {
            return Ok(());
        }
        exiled.push(card);
        if effects::ask_may(g, you, item.object, Purpose::Ask(&ASK))? {
            g.return_to_hand(&[card]);
            return Ok(());
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], exile_and_take), ..oracle::TAINTED_PACT };
