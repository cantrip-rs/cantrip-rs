use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

const FOR_EACH_OPPONENT: TargetSpec = targets::PERMANENT_OF_EACH_OPPONENT.labelled("Permanent {player} controls");

/// "For each opponent, gain control of target permanent that player controls." (CR 613.1b, 608.2b, 611.2a): each target still
/// legal is taken, all at once, and with no duration stated the control lasts until the end of the game (`gain_control_of_targets_for_good`).
pub static CARD: CardDef = CardDef { spell: spell(&[FOR_EACH_OPPONENT], effects::gain_control_of_targets_for_good), ..oracle::BLATANT_THIEVERY };
