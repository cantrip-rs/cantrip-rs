use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): the one mode is chosen as the spell is cast; the Make Camp mode asks for its own target, and only a
/// permanent card in your own graveyard is one (CR 115.1).
static MODAL: ModalDef = modes(&[
    mode(
        lands::search_up_to_basic_lands_to_hand::<2>,
        "Journey On — Search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.",
    ),
    mode(effects::return_first_target_to_hand, "Make Camp — Return target permanent card from your graveyard to your hand.")
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YOU_HAPPEN_ON_A_GLADE };
