use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, any number of other target creatures you control phase out" (CR 115.1d, 603.3d, 702.26a): any number
/// of creatures you control other than this one, chosen as the ability is put on the stack (none is allowed). The ones still legal
/// as it resolves (CR 608.2b) phase out together, with what is attached to them (CR 702.26g). Flash and vigilance are the core's,
/// read from the card's JSON keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::target_creature_phases_out, "When this creature enters, any number of other target creatures you control phase out. (Treat them and anything attached to them as though they don't exist until their controller's next turn.)")
        .targets(&[up_to(TargetSpec::ANY_NUMBER, targets::other_creature_you_control_filter)])],
    ..oracle::GUARDIAN_OF_FAITH
};
