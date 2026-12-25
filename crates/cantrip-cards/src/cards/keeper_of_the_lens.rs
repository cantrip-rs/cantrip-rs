use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LookAtFaceDown(statics::creature_you_dont_control)],
    ..oracle::KEEPER_OF_THE_LENS
};
