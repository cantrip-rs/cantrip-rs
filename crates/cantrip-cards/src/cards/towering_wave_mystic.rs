use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage, target player mills that many cards." (CR 120.2, 510.2, 701.17a): damage to anything, in
/// combat or not; one trigger for all the damage it deals at the same time, its sum the number of cards.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when(EventMask::DAMAGE, triggers::this_deals_damage), effects::target_player_mills_that_many,
        "Whenever this creature deals damage, target player mills that many cards.").targets(&[targets::PLAYER]).sums_per_subject()],
    ..oracle::TOWERING_WAVE_MYSTIC
};
