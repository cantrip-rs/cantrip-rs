use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(TAP, add_n(Mana::C, 3), "{T}: Add {C}{C}{C}.")],
    ..oracle::THRAN_DYNAMO
};
