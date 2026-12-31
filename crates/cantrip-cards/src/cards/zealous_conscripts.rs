use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, gain control of target permanent until end of turn. Untap that permanent. It gains haste until end
/// of turn." (CR 613.1b, 611.2a, 702.10): the target may be any permanent, its controller's or the caster's own; the haste matters
/// only if it is a creature. The creature's own haste is printed and needs nothing here.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_untap_haste_until_end_of_turn,
        "When this creature enters, gain control of target permanent until end of turn. Untap that permanent. It gains haste until end of turn.",
    )
    .targets(&[targets::PERMANENT])],
    ..oracle::ZEALOUS_CONSCRIPTS
};
