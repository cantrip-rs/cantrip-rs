use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets};
use cantrip_oracle as oracle;

/// "Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle" (CR 701.23): fewer may be
/// found, or none (CR 701.23b), and the library is shuffled either way.
fn search_for_two_basic_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, select::basic_land_cards(select::up_to(2)), true)?;
    Ok(())
}

/// "Choose one" (CR 700.2): the one mode is chosen as the spell is cast; the Make Camp mode asks for its own target, and only a
/// permanent card in your own graveyard is one (CR 115.1).
static MODAL: ModalDef = modes(&[
    mode(
        search_for_two_basic_lands,
        "Journey On — Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.",
    ),
    mode(effects::return_first_target_to_hand, "Make Camp — Return target permanent card from your graveyard to your hand.")
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YOU_HAPPEN_ON_A_GLADE };
