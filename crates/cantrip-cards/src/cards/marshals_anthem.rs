use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Multikicker {1}{W}" (CR 702.33c). "Creatures you control get +1/+1." (CR 613.4c) "When this enchantment enters, return up
/// to X target creature cards from your graveyard to the battlefield, where X is the number of times this enchantment was
/// kicked." (CR 601.2c, 702.33d): X targets chosen as the ability is put on the stack; those still legal enter together.
pub static CARD: CardDef = CardDef {
    kicker: multikicker(mana("{1}{W}")),
    statics: &[static_ability(Layer::PtModify, statics::your_creatures, statics::plus_pt::<1, 1>, "Creatures you control get +1/+1.")],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::return_targets_to_battlefield,
        "When this enchantment enters, return up to X target creature cards from your graveyard to the battlefield, where X is the number of times this enchantment was kicked.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD.between(0, TargetSpec::COUNTED)])],
    ..oracle::MARSHALS_ANTHEM
};
