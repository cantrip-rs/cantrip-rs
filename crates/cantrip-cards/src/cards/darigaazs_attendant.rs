use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}, Sacrifice this creature: Add {B}{R}{G}." A mana ability (CR 605.1a) with a sacrifice as part of its cost (CR 602.2b).
    abilities: &[mana_ability(cost("{1}").and(SACRIFICE_THIS), add_each(&[Mana::B, Mana::R, Mana::G]), "{1}, Sacrifice this creature: Add {B}{R}{G}.")],
    ..oracle::DARIGAAZS_ATTENDANT
};
