use cantrip_api::*;
use cantrip_mechanics::library;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    spell: spell(&[], library::search_for_two_basic_lands_onto_the_battlefield_tapped),
    ..oracle::EXPLOSIVE_VEGETATION
};
