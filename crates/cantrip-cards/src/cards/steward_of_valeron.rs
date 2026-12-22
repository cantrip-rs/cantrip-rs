use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Vigilance",
    ],
    abilities: &[
        mana_ability(TAP, add(Mana::G), "{T}: Add {G}."),
    ],
    ..oracle::STEWARD_OF_VALERON
};
