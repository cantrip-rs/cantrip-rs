use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, return target permanent to its owner's hand." (CR 603.1, 400.3). A suspended copy still has
/// haste from the suspend cast (CR 702.62a), which the suspend module grants.
pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{1}{U}"), "Suspend 3\u{2014}{1}{U}"),
        triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When this creature enters, return target permanent to its owner's hand.")
            .targets(&[targets::PERMANENT]),
    ],
    suspend: Some(SuspendDef { count: 3, cost: mana("{1}{U}") }),
    ..oracle::RIFTWING_CLOUDSKATE
};
