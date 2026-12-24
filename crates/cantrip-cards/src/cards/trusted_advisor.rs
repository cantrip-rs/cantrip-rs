use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "A blue creature you control", chosen on resolution (CR 608.2d): not optional, so with no other blue creature the Advisor
/// returns itself.
const BLUE_CREATURE: Selection = Selection::of(exactly(1), &[select::CREATURE, select::of_printed_color(Color::Blue)]).called("blue creature");

fn return_a_blue_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, BLUE_CREATURE)
}

pub static CARD: CardDef = CardDef {
    // "Your maximum hand size is increased by two." (CR 402.2)
    play_rules: &[PlayRule::MaximumHandSizeIncreased(2)],
    abilities: &[
        // "At the beginning of your upkeep, return a blue creature you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_a_blue_creature, "At the beginning of your upkeep, return a blue creature you control to its owner's hand."),
    ],
    ..oracle::TRUSTED_ADVISOR
};
