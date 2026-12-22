use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{history, tokens};
use cantrip_oracle as oracle;

/// "Morbid — When this creature enters, if a creature died this turn, create a 2/2 black Zombie creature token." (CR 603.4, 700.4).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        tokens::create_zombies::<1>,
        "Morbid — When this creature enters, if a creature died this turn, create a 2/2 black Zombie creature token.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::WAKEDANCER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
