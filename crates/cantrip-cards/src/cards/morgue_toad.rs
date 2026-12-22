use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Sacrifice this creature: Add {U}{R}." A mana ability (CR 605.1a) that adds two mana at once (CR 106.4).
    abilities: &[mana_ability(SACRIFICE_THIS, add_each(&[Mana::U, Mana::R]), "Sacrifice this creature: Add {U}{R}.")],
    ..oracle::MORGUE_TOAD
};
