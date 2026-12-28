use cantrip_api::*;
use cantrip_mechanics::{library, select};
use cantrip_oracle as oracle;

/// "Undergrowth — Search your library for a black card with mana value less than or equal to the number of creature cards in your
/// graveyard, reveal it, put it into your hand, then shuffle." (CR 701.23, 207.2c). The number is counted on resolution, with
/// every creature card in the graveyard, whatever its other types. A black card is optional to find (CR 701.23b).
fn search_black_card_up_to_creatures_in_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let creatures = g.state().graveyard_cards(player).filter(|&id| g.chars(id).is(CardType::Creature)).count() as u32;
    let rule = select::cards(select::up_to(1)).with(select::of_printed_color(Color::Black)).with(select::mana_value_at_most(creatures));
    library::find_to_hand(g, player, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_black_card_up_to_creatures_in_graveyard),
    ..oracle::MAUSOLEUM_SECRETS
};
