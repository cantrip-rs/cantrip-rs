use cantrip_api::*;
use cantrip_mechanics::effects::ask_may;
use cantrip_mechanics::library::ask_library_order;
use cantrip_mechanics::top_of_library;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

const LOOK: Question = Question::new(
    "LookAtTopThreeAndReorder",
    "look at the top three cards of your library?",
    "If you do, you put them back in any order",
    "Look",
    "Don't look",
);

/// "At the beginning of your upkeep, you may look at the top three cards of your library, then put them back in any order."
/// (CR 701.20e, 401.4): the looking is the "may"; the cards go back on top in the order the player chooses, the first highest, and
/// a library of fewer than three shows what it has (CR 609.3).
fn look_at_the_top_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if !ask_may(g, you, item.object, Purpose::Ask(&LOOK))? {
        return Ok(());
    }
    let cards = top_of_library(g, you, 3);
    if cards.is_empty() {
        return Ok(());
    }
    g.look_at(you, &cards);
    let order = ask_library_order(g, you, item.object, &cards, DestinationKind::LibraryTop)?;
    g.arrange_library(you, &order, &[]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        look_at_the_top_three,
        "At the beginning of your upkeep, you may look at the top three cards of your library, then put them back in any order.",
    )],
    ..oracle::MIRRIS_GUILE
};
