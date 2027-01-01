use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        // "Search your library for a black card, a green card, and a blue card. Put those cards into your graveyard, then shuffle."
        // (CR 701.23, 701.24) Each may be left unfound (CR 701.23b), so up to three are taken, one card for each color it is
        // matched to; a multicolored card fills any one of its colors' places and does not limit the others (the ruling).
        |g, item| {
            library::find_to_graveyard(g, item.controller, item.object, select::Selection::new(select::up_to(3)).with(select::ONE_CARD_EACH_OF_BLACK_GREEN_AND_BLUE))?;
            Ok(())
        },
        "When this creature enters, search your library for a black card, a green card, and a blue card. Put those cards into your graveyard, then shuffle.",
    )],
    ..oracle::LOTUSLIGHT_DANCERS
};
