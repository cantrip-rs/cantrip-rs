use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "{1}{G}: Create a 1/1 green Insect creature token." (CR 111.1)
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{1}{G}"), tokens::create_insects::<1>, "{1}{G}: Create a 1/1 green Insect creature token.")],
    ..oracle::ANT_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
