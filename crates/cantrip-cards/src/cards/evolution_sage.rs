use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::LANDFALL;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        LANDFALL,
        effects::proliferate,
        "Landfall \u{2014} Whenever a land you control enters, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)",
    )],
    ..oracle::EVOLUTION_SAGE
};
