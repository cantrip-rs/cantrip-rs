use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one —" (CR 700.2): one mode, chosen as the spell is cast; its target is chosen with it (CR 601.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target creature with flying.").targets(&[targets::CREATURE_WITH_FLYING]),
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CRUSHING_VINES };
