use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Gain control of target artifact until end of turn. Untap that artifact. It gains haste until end of turn." (CR 613.1b, 611.2a,
/// 702.10): the shared Act of Treason effect on an artifact; the haste is kept on the artifact until end of turn, as the text says.
/// Nothing at all if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::ARTIFACT], effects::gain_control_untap_haste_until_end_of_turn), ..oracle::METALLIC_MASTERY };
