use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "A green creature you control", chosen on resolution (CR 608.2d): not optional, and the Wildebeests may be the only choice.
const GREEN_CREATURE: Selection = Selection::of(exactly(1), &[select::CREATURE, select::of_printed_color(Color::Green)]).called("green creature");

fn return_a_green_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, GREEN_CREATURE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return a green creature you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_a_green_creature, "At the beginning of your upkeep, return a green creature you control to its owner's hand."),
    ],
    ..oracle::STAMPEDING_WILDEBEESTS
};
