use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Sacrifice this creature: Add {B}." A mana ability (CR 605.1a) whose only cost is sacrificing itself (CR 602.2b).
    abilities: &[mana_ability(SACRIFICE_THIS, add(Mana::B), "Sacrifice this creature: Add {B}.")],
    ..oracle::BLOOD_PET
};
