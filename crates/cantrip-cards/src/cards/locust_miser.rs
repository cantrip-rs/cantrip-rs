use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each opponent's maximum hand size is reduced by two" (CR 402.2, 613.11).
pub static CARD: CardDef = CardDef {
    play_rules: &[statics::each_opponents_maximum_hand_size_is_reduced_by(2)],
    ..oracle::LOCUST_MISER
};
