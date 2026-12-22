use cantrip_api::*;
use cantrip_mechanics::effects::target_player_loses_n_life_you_gain_n;
use cantrip_mechanics::targets;
use cantrip_mechanics::triggers::THIS_OR_ANOTHER_CREATURE_DIES;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    labels: &[
        "Flying",
    ],
    abilities: &[
        triggered(THIS_OR_ANOTHER_CREATURE_DIES,target_player_loses_n_life_you_gain_n::<1>, "Whenever this creature or another creature dies, target player loses 1 life and you gain 1 life.")
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::FALKENRATH_NOBLE
};
