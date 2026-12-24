use cantrip_api::*;
use cantrip_mechanics::select::{self, exactly, Selection};
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "An enchantment you control", chosen on resolution (CR 608.2d): the Chimera is an enchantment creature, so it may return
/// itself; with no enchantment it returns nothing.
const ENCHANTMENT_CHOICE: Selection = Selection::of(exactly(1), &[select::ENCHANTMENT]).called("enchantment");

fn return_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, ENCHANTMENT_CHOICE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "At the beginning of your upkeep, return an enchantment you control to its owner's hand." (CR 603.2)
        triggered(triggers::YOUR_UPKEEP, return_an_enchantment, "At the beginning of your upkeep, return an enchantment you control to its owner's hand."),
    ],
    ..oracle::RIPTIDE_CHIMERA
};
