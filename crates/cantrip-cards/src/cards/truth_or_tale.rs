use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, top_of_library};
use cantrip_oracle as oracle;

/// "Reveal the top five cards of your library and separate them into two piles. An opponent chooses one of those piles. Put a card
/// from the chosen pile into your hand, then put all other cards revealed this way on the bottom of your library in any order." (CR
/// 701.20a, 700.3, 608.2c-d, 401.4): the steps of the ruling. An empty chosen pile gives no card, and all five go to the bottom.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let revealed = top_of_library(g, you, 5);
    g.reveal(you, &revealed);
    let verb = "chooses which of the two piles you take a card from";
    let (chosen, _) = choose::you_separate_an_opponent_chooses(g, item, revealed.clone(), verb)?;
    let taken = choose::select(g, you, item.object, Purpose::PutIntoHand, chosen, select::cards(select::exactly(1)))?;
    g.return_to_hand_revealed(&taken);
    let rest: Vec<ObjectId> = revealed.into_iter().filter(|card| !taken.contains(card)).collect();
    let order = library::ask_library_order(g, you, item.object, &rest, DestinationKind::LibraryBottom)?;
    g.arrange_library(you, &[], &order);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TRUTH_OR_TALE };
