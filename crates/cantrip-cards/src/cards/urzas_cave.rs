use cantrip_api::*;
use cantrip_mechanics::library::search_for_a_land_onto_the_battlefield_tapped;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{3}").and(TAP).and(SACRIFICE_THIS),
            search_for_a_land_onto_the_battlefield_tapped,
            "{3}, {T}, Sacrifice this land: Search your library for a land card, put it onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::URZAS_CAVE
};
