use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{1}: Add {B}." A mana ability (CR 605.1a), paid with one generic mana.
    abilities: &[mana_ability(cost("{1}"), add(Mana::B), "{1}: Add {B}.")],
    ..oracle::BOG_INITIATE
};
