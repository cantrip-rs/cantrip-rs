use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{2}{G}: Create a 1/1 green Saproling creature token." (CR 111.1, 602.2).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{2}{G}"), tokens::create_a_saproling, "{2}{G}: Create a 1/1 green Saproling creature token.")],
    ..oracle::JADE_MAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
