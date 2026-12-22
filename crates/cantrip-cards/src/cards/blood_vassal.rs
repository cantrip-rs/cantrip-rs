use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            SACRIFICE_THIS,
            add_n(Mana::B, 2),
            "Sacrifice this creature: Add {B}{B}.",
        ),
    ],
    ..oracle::BLOOD_VASSAL
};
