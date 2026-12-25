use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "A white creature you control", chosen on resolution (CR 608.2d): not optional, and the Free-Riders may be the only choice.
const WHITE_CREATURE: Selection = Selection::of(exactly(1), &[select::CREATURE, select::of_printed_color(Color::White)]).called("white creature");

fn return_a_white_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, WHITE_CREATURE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return a white creature you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_a_white_creature, "At the beginning of your upkeep, return a white creature you control to its owner's hand."),
    ],
    ..oracle::EIGANJO_FREE_RIDERS
};
