use cantrip_api::*;
use cantrip_mechanics::combat;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    blocker_limits: &[combat::creatures_you_control_one_blocker_at_most],
    ..oracle::YUAN_SHAO_THE_INDECISIVE
};
