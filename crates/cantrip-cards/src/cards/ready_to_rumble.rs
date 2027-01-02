use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(effects::damage_first_target::<5>, "Ready to Rumble deals 5 damage to target creature or planeswalker.")
        .targets(&[targets::CREATURE_OR_PLANESWALKER]),
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::READY_TO_RUMBLE };
