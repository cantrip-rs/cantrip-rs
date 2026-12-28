use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {G}{G}{G}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_n(Mana::G, 3), "{T}: Add {G}{G}{G}.")],
    ..oracle::LLANOWAR_TRIBE
};
