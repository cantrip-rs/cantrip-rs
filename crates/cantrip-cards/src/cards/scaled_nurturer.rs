use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::G).when_spent(0),
        "{T}: Add {G}. When you spend this mana to cast a Dragon creature spell, you gain 2 life.",
    )],
    delayed: &[triggered(
        triggers::SPENT_ON_A_DRAGON_CREATURE_SPELL,
        effects::gain_life_amount::<2>,
        "When you spend this mana to cast a Dragon creature spell, you gain 2 life.",
    )],
    ..oracle::SCALED_NURTURER
};
