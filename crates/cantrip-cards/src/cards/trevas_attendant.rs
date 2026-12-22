use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}, Sacrifice this creature: Add {G}{W}{U}." A mana ability (CR 605.1a) with a sacrifice as part of its cost (CR 602.2b).
    abilities: &[mana_ability(cost("{1}").and(SACRIFICE_THIS), add_each(&[Mana::G, Mana::W, Mana::U]), "{1}, Sacrifice this creature: Add {G}{W}{U}.")],
    ..oracle::TREVAS_ATTENDANT
};
