use cantrip_api::*;
use cantrip_mechanics::{discover, effects, evolve, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "Discover",
    "discover X, where X is this creature's toughness?",
    "Exile from the top of your library until a nonland card with mana value X or less; cast it free or put it into your hand",
    "Discover",
    "Don't discover",
);

/// "You may discover X, where X is its toughness" (CR 701.57a, 608.2h): the toughness the creature had as it last existed on the
/// battlefield, its counters included; below zero is zero (CR 107.1b).
fn may_discover_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        let x = g.chars(item.object).toughness.map_or(0, |toughness| toughness.max(0) as u32);
        discover::discover(g, item.controller, x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        triggered(triggers::THIS_DIES, may_discover_its_toughness, "When this creature dies, you may discover X, where X is its toughness."),
    ],
    ..oracle::DINOSAUR_EGG
};
