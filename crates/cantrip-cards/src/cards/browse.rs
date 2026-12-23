use cantrip_api::*;
use cantrip_mechanics::{choose, select, top_of_library};
use cantrip_oracle as oracle;

/// "{2}{U}{U}: Look at the top five cards of your library, put one of them into your hand, and exile the rest." (CR 701.20e, 400.3):
/// the cards are looked at, the one taken is chosen by the player (exactly one, since "one of them" is not an option), and the rest
/// are exiled together. A library with fewer than five shows what it has (CR 609.3); an empty one has nothing to look at.
fn look_at_the_top_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let looked = top_of_library(g, you, 5);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let chosen = choose::select(g, you, item.object, Purpose::PutIntoHand, looked.clone(), select::cards(select::exactly(1)))?;
    g.return_to_hand(&chosen);
    let rest: Vec<ObjectId> = looked.iter().copied().filter(|c| !chosen.contains(c)).collect();
    g.exile_all(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{2}{U}{U}"),
        look_at_the_top_five,
        "{2}{U}{U}: Look at the top five cards of your library, put one of them into your hand, and exile the rest.",
    )],
    ..oracle::BROWSE
};
