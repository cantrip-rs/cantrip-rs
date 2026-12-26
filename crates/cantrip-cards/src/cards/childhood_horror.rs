use cantrip_api::*;
use cantrip_mechanics::combat::this_cant_block_while_threshold;
use cantrip_mechanics::statics::{itself_with_threshold, plus_pt};
use cantrip_oracle as oracle;

/// Threshold (CR 207.2c): +2/+2 in the power and toughness layer (CR 613.4c), and "can't block" as a rule about the creature
/// (CR 509.1b), which it doesn't gain as an ability.
pub static CARD: CardDef = CardDef {
    block_rules: &[this_cant_block_while_threshold],
    statics: &[static_ability(
        Layer::PtModify,
        itself_with_threshold,
        plus_pt::<2, 2>,
        "Threshold \u{2014} As long as there are seven or more cards in your graveyard, this creature gets +2/+2 and can't block.",
    )],
    ..oracle::CHILDHOOD_HORROR
};
