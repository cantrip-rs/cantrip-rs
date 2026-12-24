use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::haunt::{self, THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        haunt::trigger("Haunt (When this creature dies, exile it haunting target creature.)"),
        triggered(THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES, effects::destroy_first_target, "When this creature enters or the creature it haunts dies, destroy target creature that was dealt damage this turn.")
            .targets(&[targets::CREATURE_THAT_WAS_DEALT_DAMAGE_THIS_TURN]),
    ],
    ..oracle::ORZHOV_EUTHANIST
};
