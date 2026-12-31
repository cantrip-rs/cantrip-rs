use cantrip_api::*;
use cantrip_mechanics::{library, top_of_library};
use cantrip_oracle as oracle;

/// "Look at the top four cards of your library. Put one of them into your hand and the rest into your graveyard. You gain life
/// equal to the greatest power among creature cards put into your graveyard this way." (CR 701.20e, 208.1, 107.1b): only the
/// cards that arrived in the graveyard count, not one a replacement effect sent elsewhere; no creature card there, or a
/// greatest power of 0 or less, gains nothing.
fn taste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let looked = top_of_library(g, item.controller, 4);
    library::look_at_top_take_one_rest_to_graveyard(g, item.controller, item.object, 4)?;
    let greatest = looked
        .into_iter()
        .filter_map(|card| g.found_after_move(card))
        .filter(|&card| g.state().zone(Zone::graveyard(item.controller)).contains(&card) && g.chars(card).is(CardType::Creature))
        .filter_map(|card| g.chars(card).power)
        .max();
    if let Some(power) = greatest.filter(|&power| power > 0) {
        g.gain_life(item.controller, power);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], taste), ..oracle::DISCERNING_TASTE };
