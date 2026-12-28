use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP,
        add(Mana::U).when_spent(0),
        "{T}: Add {U}. When you spend this mana to cast a Dragon creature spell, scry 2.",
    )],
    delayed: &[triggered(
        triggers::SPENT_ON_A_DRAGON_CREATURE_SPELL,
        effects::scry_two,
        "When you spend this mana to cast a Dragon creature spell, scry 2.",
    )],
    ..oracle::LAPIS_ORB_OF_DRAGONKIND
};
