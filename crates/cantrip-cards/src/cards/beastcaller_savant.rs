use cantrip_api::*;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Haste",
    ],
    abilities: &[
        mana_ability(
        TAP,
        add_any_color(1).only_for(ManaRestriction::CREATURE_SPELLS),
        "{T}: Add one mana of any color. Spend this mana only to cast a creature spell.",
    ),
    ],
    ..oracle::BEASTCALLER_SAVANT
};
