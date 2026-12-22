use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Discard a card, Sacrifice this creature: Add {B}{B}{B}." A mana ability (CR 605.1a); its cost discards a card and sacrifices it (CR 602.2b).
    abilities: &[mana_ability(discard_cards(1).and(SACRIFICE_THIS), add_each(&[Mana::B, Mana::B, Mana::B]), "Discard a card, Sacrifice this creature: Add {B}{B}{B}.")],
    ..oracle::OVEREAGER_APPRENTICE
};
