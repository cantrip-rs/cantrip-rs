use cantrip_api::*;
use cantrip_mechanics::{library, select, vote};
use cantrip_oracle as oracle;

/// "For each Redhorn Pass vote, search your library for a basic land card and put it onto the battlefield tapped. If you search
/// your library this way, shuffle. For each Mines of Moria vote, return a card from your graveyard to your hand. Exile Travel
/// Through Caradhras." The searches before the shuffle are one search for that many cards (CR 701.23h); with no Redhorn Pass
/// vote the library is not shuffled.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [redhorn, moria] = vote::for_options::<2>(g, item, &CARD)?.map(|voters| count_u32(voters.len()));
    if redhorn > 0 {
        library::find_to_battlefield(g, item.controller, item.object, select::basic_land_cards(select::up_to(redhorn)), true)?;
    }
    library::return_a_card_from_your_graveyard(g, item, select::cards(select::as_many_as_can(moria)))?;
    g.end_sentence();
    g.exile_all(&[item.object]);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), labels: &["Redhorn Pass", "Mines of Moria"], ..oracle::TRAVEL_THROUGH_CARADHRAS };
