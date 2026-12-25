use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes blocked, you may return it to its owner's hand." (CR 509.1h, 603.2): asked as the
/// trigger resolves. The creature is removed from combat before combat damage (ruling 2019-06-14), so it deals and takes no combat
/// damage.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BECAME_BLOCKED, triggers::creature_you_control_becomes_blocked),
        effects::may_return_subject_to_hand,
        "Whenever a creature you control becomes blocked, you may return it to its owner's hand.",
    )],
    ..oracle::CUNNING_EVASION
};
