use cantrip_api::*;
use cantrip_mechanics::{library, statics, triggers};
use cantrip_oracle as oracle;

/// "As long as this creature is on the battlefield": where a static ability works anyway (CR 113.6), so as a spell and in every
/// other zone it is a creature card and no land, cast and not played.
pub static BACK: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    statics: &[static_ability(
        Layer::Type,
        statics::itself,
        statics::land_too,
        "As long as this creature is on the battlefield, it's a land in addition to its other types.",
    )],
    ..oracle::AWAKENED_SKYCLAVE
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        library::search_for_two_basic_lands_onto_the_battlefield_tapped,
        "When this Siege enters, search your library for up to two basic land cards, put them onto the battlefield tapped, then shuffle.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_ZENDIKAR
};
