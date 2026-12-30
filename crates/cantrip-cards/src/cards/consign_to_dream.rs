use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target permanent to its owner's hand. If that permanent is red or green, put it on top of its owner's library instead."
/// (CR 400.3, 608.2c): the colours are those it has as the spell resolves, read before it leaves (CR 608.2h).
fn return_it_or_put_it_on_top_if_red_or_green(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = &g.chars(permanent).colors;
    let red_or_green = colors.has(g.words(item.object).color(Color::Red)) || colors.has(g.words(item.object).color(Color::Green));
    if red_or_green {
        effects::put_first_target_on_top_of_library(g, item)
    } else {
        effects::return_first_target_to_hand(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT], return_it_or_put_it_on_top_if_red_or_green),
    ..oracle::CONSIGN_TO_DREAM
};
