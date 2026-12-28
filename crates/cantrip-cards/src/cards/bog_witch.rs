use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{B}, {T}, Discard a card: Add {B}{B}{B}." (CR 605.1a): the discard is paid as part of the cost (CR 118.1).
    abilities: &[mana_ability(
        cost("{B}").and(TAP).and(discard_cards(1)),
        add_each(&[Mana::B, Mana::B, Mana::B]),
        "{B}, {T}, Discard a card: Add {B}{B}{B}.",
    )],
    ..oracle::BOG_WITCH
};
