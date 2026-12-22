use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance",
    ],
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}. ({C} represents colorless mana.)"),
    ],
    ..oracle::WARDEN_OF_GEOMETRIES
};
