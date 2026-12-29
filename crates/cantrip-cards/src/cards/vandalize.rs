use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one or both —" (CR 700.2): each chosen mode has its own target, chosen as the spell is cast (CR 700.2c, 601.2c).
/// The chosen modes are done in the order printed (CR 608.2c), and one that has no legal target is skipped (CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target land.").targets(&[targets::LAND]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::VANDALIZE };
