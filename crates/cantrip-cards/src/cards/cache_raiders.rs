use cantrip_api::*;
use cantrip_mechanics::select::{exactly, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "A permanent you control", chosen on resolution (CR 608.2d): no part narrows the choice, so any permanent the player controls
/// may be returned, the Raiders included; with none it returns nothing.
const PERMANENT: Selection = Selection::new(exactly(1)).called("permanent");

fn return_a_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, PERMANENT)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return a permanent you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_a_permanent, "At the beginning of your upkeep, return a permanent you control to its owner's hand."),
    ],
    ..oracle::CACHE_RAIDERS
};
