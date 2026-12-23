use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

/// "Non-Eye creatures you control can't attack. This creature can't be blocked except by Walls." (CR 604.1).
pub static CARD: CardDef = CardDef {
    block_rules: &[combat::cant_be_blocked_except_by_walls],
    attack_rules: &[combat::non_eye_creatures_you_control_cant_attack],
    ..oracle::EVIL_EYE_OF_ORMS_BY_GORE
};
