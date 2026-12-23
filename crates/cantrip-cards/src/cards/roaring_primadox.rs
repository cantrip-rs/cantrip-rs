use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "A creature you control", chosen on resolution (CR 608.2d): not optional, so with no creature it returns nothing; the
/// Primadox may be the only choice.
const CREATURE: Selection = Selection::of(exactly(1), &[select::CREATURE]).called("creature");

fn return_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, CREATURE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return a creature you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_a_creature, "At the beginning of your upkeep, return a creature you control to its owner's hand."),
    ],
    ..oracle::ROARING_PRIMADOX
};
