use cantrip_api::*;
use cantrip_mechanics::{lands, mutate};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{2}{G}"), "Mutate {2}{G}")],
    abilities: &[triggered(mutate::THIS_MUTATES, |g, item| lands::search_basic_land_to_battlefield(g, item.controller, item.object, true), "Whenever this creature mutates, search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")],
    ..oracle::MIGRATORY_GREATHORN
};
