use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new(
    "SearchLibrary",
    "search your library for up to two basic land cards?",
    "Reveal them, put them into your hand, then shuffle",
    "Search",
    "Don't search",
);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_DIES,
            |g, item| lands::may_search_basic_lands_to_hand(g, item, 2, &ASK),
            "When this creature dies, you may search your library for up to two basic land cards, reveal them, put them into your hand, then shuffle.",
        ),
        ability(cost("{2}").and(SACRIFICE_THIS), |g, item| effects::draw(g, item, 1), "{2}, Sacrifice this creature: Draw a card."),
    ],
    ..oracle::YAVIMAYA_ELDER
};
