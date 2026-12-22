use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "{R}: Add {B}." A mana ability (CR 605.1a): no target, no stack, and it is paid with the {R} the cost names.
    abilities: &[mana_ability(cost("{R}"), add(Mana::B), "{R}: Add {B}.")],
    ..oracle::AGENT_OF_STROMGALD
};
