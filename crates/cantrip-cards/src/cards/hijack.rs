use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target artifact or creature until end of turn. Untap it. It gains haste until end of turn." (CR 613.1b, 611.2a,
/// 702.10): the shared Act of Treason effect, which takes the target object whichever of the two it is. Nothing at all if the target
/// is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT_OR_CREATURE], effects::gain_control_untap_haste_until_end_of_turn), ..oracle::HIJACK };
