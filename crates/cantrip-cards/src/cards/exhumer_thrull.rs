use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_mechanics::haunt::{self, THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        haunt::trigger("Haunt (When this creature dies, exile it haunting target creature.)"),
        triggered(THIS_ENTERS_OR_THE_CREATURE_IT_HAUNTS_DIES, effects::return_first_target_to_hand, "When this creature enters or the creature it haunts dies, return target creature card from your graveyard to your hand.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::EXHUMER_THRULL
};
