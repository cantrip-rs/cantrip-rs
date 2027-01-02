use cantrip_api::*;
use cantrip_mechanics::{choose, library, players, select, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top ten cards of your library. Starting with the next opponent in turn order, each opponent chooses a different nonland
/// card from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order." Each
/// opponent in turn order from you, knowing what those before chose (CR 101.4b), chooses one nonland card that none of them did (an opponent with none left to choose chooses
/// nothing). The chosen cards go to hand from the top ten; the rest go to the bottom in a random order
/// (`library::rest_to_bottom_in_random_order`), skipping the cards that left the library.
fn manifold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 10);
    g.reveal(you, &top);
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().turn_order_from(you).filter(|&player| player != you).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let candidates: Vec<ObjectId> = top.iter().copied().filter(|&card| !g.chars(card).is(CardType::Land) && !chosen.contains(&card)).collect();
        chosen.extend(choose::select(g, opponent, item.object, Purpose::PutIntoHand, candidates, select::cards(select::exactly(1)))?);
        Ok(())
    })?;
    g.return_to_hand_revealed(&chosen);
    library::rest_to_bottom_in_random_order(g, you, &top);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], manifold), ..oracle::MANIFOLD_INSIGHTS };
