use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top ten cards of your library. Starting with the next opponent in turn order, each opponent chooses a different nonland
/// card from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order." Each
/// opponent in turn order chooses one nonland card that no earlier opponent chose (an opponent with none left to choose chooses
/// nothing). The chosen cards go to hand from the top ten; the rest go to the bottom in a random order
/// (`library::rest_to_bottom_in_random_order`), skipping the cards that left the library.
fn manifold(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = top_of_library(g, you, 10);
    g.reveal(you, &top);
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let mut chosen: Vec<ObjectId> = Vec::new();
    for opponent in opponents {
        let candidates: Vec<ObjectId> = top.iter().copied().filter(|&card| !g.chars(card).is(CardType::Land) && !chosen.contains(&card)).collect();
        if let Some(&card) = choose::select(g, opponent, item.object, Purpose::PutIntoHand, candidates, select::cards(select::exactly(1)))?.first() {
            chosen.push(card);
        }
    }
    g.return_to_hand_revealed(&chosen);
    library::rest_to_bottom_in_random_order(g, you, &top);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], manifold), ..oracle::MANIFOLD_INSIGHTS };
