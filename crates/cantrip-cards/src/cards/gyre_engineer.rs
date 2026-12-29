use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {G}{U}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_each(&[Mana::G, Mana::U]), "{T}: Add {G}{U}.")],
    ..oracle::GYRE_ENGINEER
};
