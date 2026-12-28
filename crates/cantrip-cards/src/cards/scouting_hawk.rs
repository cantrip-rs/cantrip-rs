use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{an_opponent_controls_more_lands, lands};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        lands::search_for_a_basic_plains_tapped,
        "Keen Sight — When this creature enters, if an opponent controls more lands than you, search your library for a basic Plains card, put it onto the battlefield tapped, then shuffle.",
    )
    .condition(an_opponent_controls_more_lands)],
    ..oracle::SCOUTING_HAWK
};
