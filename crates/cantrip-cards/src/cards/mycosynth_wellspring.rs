use cantrip_api::*;
use cantrip_mechanics::{lands, triggers::THIS_ENTERS_OR_DIES};
use cantrip_oracle as oracle;

/// "When this artifact enters or is put into a graveyard from the battlefield, you may search your library for a basic land card,
/// reveal it, put it into your hand, then shuffle." (CR 603.2, 603.6a, 603.10a, 701.23): one triggered ability for both events, the
/// second looked back on as the artifact last existed; the controller is asked first each time (CR 603.5), and a declined search
/// shuffles nothing.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS_OR_DIES,
        |g, item| lands::may_search_basic_land_to_hand(g, item.controller, item.object),
        "When this artifact enters or is put into a graveyard from the battlefield, you may search your library for a basic land card, reveal it, put it into your hand, then shuffle.",
    )],
    ..oracle::MYCOSYNTH_WELLSPRING
};
