use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}, Sacrifice this creature: Add {W}{U}{B}." A mana ability (CR 605.1a) with a sacrifice as part of its cost (CR 602.2b).
    abilities: &[mana_ability(cost("{1}").and(SACRIFICE_THIS), add_each(&[Mana::W, Mana::U, Mana::B]), "{1}, Sacrifice this creature: Add {W}{U}{B}.")],
    ..oracle::DROMARS_ATTENDANT
};
