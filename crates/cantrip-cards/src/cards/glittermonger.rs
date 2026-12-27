use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{T}"), tokens::create_a_treasure, "{T}: Create a Treasure token.")],
    ..oracle::GLITTERMONGER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
