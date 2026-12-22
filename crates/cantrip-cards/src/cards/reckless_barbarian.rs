use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            SACRIFICE_THIS,
            add_n(Mana::R, 2),
            "Sacrifice this creature: Add {R}{R}.",
        ),
    ],
    ..oracle::RECKLESS_BARBARIAN
};
