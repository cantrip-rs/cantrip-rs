use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers};
use cantrip_oracle as oracle;

/// "Non-Eye creatures you control can't attack." (CR 508.1c, 604.1). "Whenever this creature becomes blocked by a creature, destroy
/// that creature." (CR 509.3d, 603.2).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::becomes_blocked_by_a_creature),
        effects::destroy_subject,
        "Whenever this creature becomes blocked by a creature, destroy that creature.",
    )],
    attack_rules: &[combat::non_eye_creatures_you_control_cant_attack],
    ..oracle::EVIL_EYE_OF_URBORG
};
