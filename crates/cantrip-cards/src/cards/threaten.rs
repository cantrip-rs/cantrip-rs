use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Untap target creature and gain control of it until end of turn. That creature gains haste until end of turn." (CR 608.2c, 613.1b,
/// 611.2a, 702.10): untapped first, while its old controller still controls it. Nothing if the target is no longer legal (CR 608.2b).
pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effects::untap_gain_control_and_haste_until_end_of_turn), ..oracle::THREATEN };
