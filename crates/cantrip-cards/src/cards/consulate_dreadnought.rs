use cantrip_api::*;
use cantrip_mechanics::crew;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        crew::crew(6, "Crew 6 (Tap any number of creatures you control with total power 6 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::CONSULATE_DREADNOUGHT
};
