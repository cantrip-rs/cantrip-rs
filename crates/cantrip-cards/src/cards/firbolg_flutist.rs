use cantrip_api::*;
use cantrip_mechanics::{effects, myriad, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, gain control of target creature you don't control until end of turn. Untap it. It gains haste and
/// myriad until end of turn." (CR 611.2a, 701.26b, 702.10, 702.116a): the shared steal that grants one of the card's delayed
/// abilities, here myriad's trigger, delayed 1, as Duke Ulder Ravengard grants it. Nothing happens if the target is no longer
/// legal as this resolves (CR 608.2b).
pub static CARD: CardDef = CardDef {
    // The granted myriad: its exile (delayed 0) and its trigger (delayed 1), as Duke Ulder Ravengard lists them.
    delayed: &[myriad::EXILE, myriad::TRIGGER],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::gain_control_untap_haste_and_grant_until_end_of_turn::<1>,
        "When this creature enters, gain control of target creature you don't control until end of turn. Untap it. It gains haste and myriad until end of turn.",
    )
    .targets(&[targets::CREATURE_YOU_DONT_CONTROL])],
    ..oracle::FIRBOLG_FLUTIST
};
