use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{effects, regenerate, triggers};
use cantrip_oracle as oracle;

/// "A black creature you control", chosen on resolution (CR 608.2d): not optional, so with a single black creature (this one)
/// it returns itself; with none it returns nothing. Nothing is targeted (CR 115.10a), so hexproof and protection do not limit the choice.
const BLACK_CREATURE: Selection = Selection::of(exactly(1), &[select::CREATURE, select::of_printed_color(Color::Black)]).called("black creature");

fn return_a_black_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, BLACK_CREATURE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return a black creature you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_a_black_creature, "At the beginning of your upkeep, return a black creature you control to its owner's hand."),
        // "{1}{B}: Regenerate this creature." (CR 701.19)
        ability(cost("{1}{B}"), regenerate::this_effect, "{1}{B}: Regenerate this creature."),
    ],
    ..oracle::SKULL_COLLECTOR
};
