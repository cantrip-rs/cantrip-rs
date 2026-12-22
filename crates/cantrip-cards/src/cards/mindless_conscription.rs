use cantrip_api::*;
use cantrip_mechanics::amass::amass_zombies;
use cantrip_mechanics::{tokens, triggers::{THIS_ENTERS, YOU_DRAW_YOUR_THIRD_CARD}};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_ARMY];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, amass_zombies::<3>, "When this enchantment enters, amass Zombies 3."),
        triggered(YOU_DRAW_YOUR_THIRD_CARD, amass_zombies::<3>, "Whenever you draw your third card each turn, amass Zombies 3."),
    ],
    ..oracle::MINDLESS_CONSCRIPTION
};
