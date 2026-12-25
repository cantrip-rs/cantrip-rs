use cantrip_api::*;
use cantrip_mechanics::select::{self, as_many_as_can, Selection};
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "A blue or black creature you control", chosen on resolution (CR 608.2d): not optional, so this creature returns itself when it
/// is the only one. The color words follow a change of the text (CR 612.2).
const BLUE_OR_BLACK_CREATURE: Selection =
    Selection::of(as_many_as_can(1), &[select::CREATURE, select::of_either_printed_color::<{ Color::Blue as u8 }, { Color::Black as u8 }>()]).called("blue or black creature");

fn return_a_blue_or_black_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_a_permanent_you_control_to_hand(g, item, BLUE_OR_BLACK_CREATURE)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, return_a_blue_or_black_creature, "When this creature enters, return a blue or black creature you control to its owner's hand."),
        triggered(THIS_ENTERS, effects::each_player_discards_a_card, "When this creature enters, each player discards a card."),
    ],
    ..oracle::MARSH_CROCODILE
};
