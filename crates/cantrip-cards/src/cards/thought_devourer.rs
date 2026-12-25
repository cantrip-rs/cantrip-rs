use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Your maximum hand size is reduced by four" (CR 402.2, 613.11). Flying is printed.
pub static CARD: CardDef = CardDef {
    play_rules: &[statics::your_maximum_hand_size_is_reduced_by(4)],
    ..oracle::THOUGHT_DEVOURER
};
