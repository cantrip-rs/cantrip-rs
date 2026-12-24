use cantrip_api::*;
use cantrip_mechanics::{an_opponent_controls_more_lands, lands, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("SearchLibrary", "search your library for up to three basic land cards?", "Reveal them and put them into your hand, then shuffle", "Search", "Don't search");

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::YOUR_UPKEEP, |g, item| lands::may_search_basic_lands_to_hand(g, item, 3, &ASK), "At the beginning of your upkeep, if an opponent controls more lands than you, you may search your library for up to three basic land cards, reveal them, put them into your hand, then shuffle.")
        .condition(an_opponent_controls_more_lands)],
    ..oracle::LAND_TAX
};
