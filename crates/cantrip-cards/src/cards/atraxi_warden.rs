use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, exile up to one target tapped creature." (CR 603.1, 115.1, 608.2b, 701.13a). The target is a
/// tapped creature when it is chosen and when the ability resolves; a creature untapped by then is not exiled. Choosing no
/// target is allowed by "up to one".
pub static CARD: CardDef = CardDef {
    abilities: &[
        suspend::ability(mana("{1}{W}"), "Suspend 5\u{2014}{1}{W}"),
        triggered(THIS_ENTERS, effects::exile_first_target, "When this creature enters, exile up to one target tapped creature.")
            .targets(&[targets::TAPPED_CREATURE.optional()]),
    ],
    suspend: Some(SuspendDef { count: 5, cost: mana("{1}{W}") }),
    ..oracle::ATRAXI_WARDEN
};
