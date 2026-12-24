use cantrip_api::*;
use cantrip_mechanics::lands::may_search_for_a_plains_tapped;
use cantrip_mechanics::triggers::THIS_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::W), "{T}: Add {W}."),
        triggered(
            THIS_DIES,
            |g, item| may_search_for_a_plains_tapped(g, item).map(|_| ()),
            "When Flagstones of Trokair is put into a graveyard from the battlefield, you may search your library for a Plains card, put it onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::FLAGSTONES_OF_TROKAIR
};
