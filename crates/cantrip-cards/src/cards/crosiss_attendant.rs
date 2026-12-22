use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}, Sacrifice this creature: Add {U}{B}{R}." A mana ability (CR 605.1a) with a sacrifice as part of its cost (CR 602.2b).
    abilities: &[mana_ability(cost("{1}").and(SACRIFICE_THIS), add_each(&[Mana::U, Mana::B, Mana::R]), "{1}, Sacrifice this creature: Add {U}{B}{R}.")],
    ..oracle::CROSISS_ATTENDANT
};
