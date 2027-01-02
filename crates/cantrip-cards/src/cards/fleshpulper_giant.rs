use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may destroy target creature with toughness 2 or less." (CR 603.2, 115.1, 701.8a). The toughness is
/// read as the target is chosen and again as the trigger resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        effects::may_destroy_first_target,
        "When this creature enters, you may destroy target creature with toughness 2 or less.",
    )
    .targets(&[target(targets::creature_with_toughness_at_most::<2>)])],
    ..oracle::FLESHPULPER_GIANT
};
