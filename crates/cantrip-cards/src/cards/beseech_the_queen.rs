use cantrip_api::*;
use cantrip_mechanics::{library, lands_you_control, select};
use cantrip_oracle as oracle;

/// "Search your library for a card with mana value less than or equal to the number of lands you control, reveal it, put it
/// into your hand, then shuffle." (CR 701.23, 202.3): the number is counted as the spell resolves, lands the other players
/// control not counting; the card found is any card, and none may be found (CR 701.23b).
fn search_for_a_card_up_to_lands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands = lands_you_control(g, item.controller) as u32;
    let rule = select::cards(select::up_to(1)).with(select::mana_value_at_most(lands));
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], search_for_a_card_up_to_lands_you_control),
    ..oracle::BESEECH_THE_QUEEN
};
