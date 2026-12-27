use cantrip_api::*;
use cantrip_mechanics::{tokens, typecycling};
use cantrip_oracle as oracle;

/// "Create four 1/1 white Bird creature tokens with flying." (CR 111.1)
pub static CARD: CardDef = CardDef {
    spell: spell(&[], tokens::create_birds::<4>),
    abilities: &[typecycling::basic_landcycling(mana("{2}"), "Basic landcycling {2}")],
    ..oracle::MIGRATORY_ROUTE
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
