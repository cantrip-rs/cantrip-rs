use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both —" (CR 700.2): one or two modes, each with its own target; the modes are carried out in the order printed
/// (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target nonbasic land.").targets(&[targets::NONBASIC_LAND]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FISSURE_VENT };
