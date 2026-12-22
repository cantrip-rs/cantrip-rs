use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Discard a card: Add {B}." A mana ability (CR 605.1a) whose cost is discarding a card (CR 602.2b). Flying comes from the JSON.
    abilities: &[mana_ability(discard_cards(1), add(Mana::B), "Discard a card: Add {B}.")],
    ..oracle::SKIRGE_FAMILIAR
};
