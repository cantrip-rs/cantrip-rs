use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Search your library for a white card, a blue card, a black card, a red card, and a green card. Reveal those cards, put them
/// into your hand, then shuffle." (CR 701.23, 701.24a): up to five cards, one for each color it is taken as.
fn search_for_one_of_each_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::new(select::up_to(5)).with(select::ONE_CARD_OF_EACH_COLOR);
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], search_for_one_of_each_color), ..oracle::CONFLUX };
