use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::haunt::{self, THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        haunt::trigger("Haunt (When this creature dies, exile it haunting target creature.)"),
        triggered(THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES, effects::target_player_loses_n_life_you_gain_n::<2>, "When this creature enters or the creature it haunts dies, target player loses 2 life and you gain 2 life.")
            .targets(&[targets::PLAYER]),
    ],
    ..oracle::BLIND_HUNTER
};
