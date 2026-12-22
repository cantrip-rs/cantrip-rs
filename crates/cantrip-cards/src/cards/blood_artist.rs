use cantrip_api::*;
use cantrip_mechanics::effects::target_player_loses_n_life_you_gain_n;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_OR_ANOTHER_CREATURE_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "Whenever this creature or another creature dies" (CR 700.4, 603.10a, 700.7): any creature, and Blood Artist itself whatever
    // it is as it dies, looked back on, so Blood Artist dying with others triggers for each of them (the ruling). "... target player
    // loses 1 life and you gain 1 life" (CR 119.3): with its target gone the ability doesn't resolve (CR 608.2b) and nothing is gained.
    abilities: &[triggered(THIS_OR_ANOTHER_CREATURE_DIES,target_player_loses_n_life_you_gain_n::<1>, "Whenever this creature or another creature dies, target player loses 1 life and you gain 1 life.")
        .targets(&[targets::PLAYER])],
    ..oracle::BLOOD_ARTIST
};
