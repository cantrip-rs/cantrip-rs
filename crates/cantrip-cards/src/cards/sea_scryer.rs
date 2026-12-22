use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        mana_ability(cost("{1}").and(TAP), add(Mana::U), "{1}, {T}: Add {U}."),
    ],
    ..oracle::SEA_SCRYER
};
