use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "As an additional cost to cast this spell, sacrifice a creature." (CR 118.8, 701.21a): any creature you control, an artifact or a
/// black one too. "Gain control of target nonartifact, nonblack creature." (CR 613.1b, 611.2a): for good. The target is chosen before
/// the cost is paid (CR 601.2c, 601.2h).
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONARTIFACT_NONBLACK_CREATURE], effects::gain_control_of_target),
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::RITUAL_OF_THE_MACHINE
};
