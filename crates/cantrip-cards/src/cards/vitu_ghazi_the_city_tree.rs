use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];

/// "{T}: Add {C}." "{2}{G}{W}, {T}: Create a 1/1 green Saproling creature token."
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{2}{G}{W}").and(TAP), tokens::create_a_saproling, "{2}{G}{W}, {T}: Create a 1/1 green Saproling creature token."),
    ],
    ..oracle::VITU_GHAZI_THE_CITY_TREE
};
