use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Sacrifice this creature: Add {W}{U}{B}{R}{G}." A mana ability (CR 605.1a) that adds five mana, one of each color.
    abilities: &[mana_ability(SACRIFICE_THIS, add_each(&[Mana::W, Mana::U, Mana::B, Mana::R, Mana::G]), "Sacrifice this creature: Add {W}{U}{B}{R}{G}.")],
    ..oracle::COMPOSITE_GOLEM
};
