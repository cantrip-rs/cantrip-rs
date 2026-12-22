use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {U}." - its mana ability (CR 605.1a); its type line is Artifact Creature - Myr, so it is an artifact (CR 205.2a), not a land.
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add(Mana::U), "{T}: Add {U}.")],
    ..oracle::SILVER_MYR
};
