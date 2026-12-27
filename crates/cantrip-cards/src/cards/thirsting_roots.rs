use cantrip_api::*;
use cantrip_mechanics::{effects, lands};
use cantrip_oracle as oracle;

/// "Choose one — Search your library for a basic land card, reveal it, put it into your hand, then shuffle. / Proliferate."
/// (CR 700.2): one mode is chosen as the spell is cast (CR 700.2a). The search is the controller's own, and the proliferate takes no
/// target (CR 701.34a).
static MODAL: ModalDef = modes(&[
    mode(
        |g, item| lands::search_basic_land_to_hand(g, item.controller, item.object),
        "Search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
    ),
    mode(effects::proliferate, "Proliferate."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::THIRSTING_ROOTS };
