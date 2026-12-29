use cantrip_api::*;
use cantrip_oracle as oracle;

/// "{T}: Add {C}{G}." (CR 605.1a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_each(&[Mana::C, Mana::G]), "{T}: Add {C}{G}.")],
    ..oracle::NANTUKO_ELDER
};
