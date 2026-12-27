use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets, triggers::THIS_ENTERS_OR_TURNED_FACE_UP};
use cantrip_oracle as oracle;

/// "Another target creature you control gets +3/+0 until end of turn" (CR 611.2a). The trigger fires when it enters (cast
/// face up) and when it is turned face up, and nowhere else. Morph {2}{U}{R}{W} (CR 702.37a).
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{2}{U}{R}{W}")), "Morph {2}{U}{R}{W}")],
    abilities: &[triggered(
        THIS_ENTERS_OR_TURNED_FACE_UP,
        effects::target_creature_gets::<3, 0>,
        "When this creature enters or is turned face up, another target creature you control gets +3/+0 until end of turn.",
    )
    .targets(&[targets::OTHER_CREATURE_YOU_CONTROL])],
    ..oracle::EFREET_WEAPONMASTER
};
