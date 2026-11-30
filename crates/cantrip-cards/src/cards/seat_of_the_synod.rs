use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {U}." - its mana ability (CR 605.1a); being an artifact and a land is its type line (CR 205.2a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    ..oracle::SEAT_OF_THE_SYNOD
};
