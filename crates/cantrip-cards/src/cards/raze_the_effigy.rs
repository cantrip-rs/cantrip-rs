use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::target_creature_gets::<2, 2>, "Target attacking creature gets +2/+2 until end of turn.")
        .targets(&[targets::ATTACKING_CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::RAZE_THE_EFFIGY };
