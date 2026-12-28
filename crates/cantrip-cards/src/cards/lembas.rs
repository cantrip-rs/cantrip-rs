use cantrip_api::*;
use cantrip_mechanics::{effects, library, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::scry_then_draw::<1>, "When this artifact enters, scry 1, then draw a card."),
        ability(cost("{2}, {T}").and(SACRIFICE_THIS), effects::gain_three_life,"{2}, {T}, Sacrifice this artifact: You gain 3 life."),
        // The library is shuffled even if the card has left the graveyard by then (CR 701.24c).
        triggered(
            triggers::THIS_DIES,
            |g, item| library::put_what_this_became_into_library(g, item, LibraryPlace::ShuffledIn).map(drop),
            "When this artifact is put into a graveyard from the battlefield, its owner shuffles it into their library.",
        ),
    ],
    ..oracle::LEMBAS
};
