use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::destroy_first_target, "When this artifact enters, destroy target permanent.").targets(&[targets::PERMANENT]),
        triggered(triggers::THIS_DIES, effects::return_what_it_became_to_hand, "When this artifact is put into a graveyard from the battlefield, return it to its owner's hand."),
    ],
    ..oracle::SPINE_OF_ISH_SAH
};
