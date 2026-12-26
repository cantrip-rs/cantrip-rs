use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Return target permanent to its owner's hand.")
        .targets(&[targets::PERMANENT]),
    mode(effects::destroy_first_target_no_regen, "Destroy target nonblack creature. It can't be regenerated.")
        .targets(&[targets::NONBLACK_CREATURE]),
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CROSISS_CHARM };
