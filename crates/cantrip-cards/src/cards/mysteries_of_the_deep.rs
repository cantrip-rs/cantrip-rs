use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Draw two cards. Landfall — If you had a land enter the battlefield under your control this turn, draw three cards instead."
/// (CR 121.1, 608.2h): the land is looked at as the spell resolves.
fn draw_two_or_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = if history::land_entered_under_control_this_turn(g.history(), item.controller) { 3 } else { 2 };
    effects::draw(g, item, cards)
}

pub static CARD: CardDef = CardDef { spell: spell(&[], draw_two_or_three), ..oracle::MYSTERIES_OF_THE_DEEP };
