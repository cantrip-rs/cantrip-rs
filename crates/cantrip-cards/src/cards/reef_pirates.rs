use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals damage to an opponent, that player mills a card." (CR 120.2, 701.17a): any damage, in combat or not,
/// one card however much it is.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent), effects::that_player_mills::<1>,
        "Whenever this creature deals damage to an opponent, that player mills a card.")],
    ..oracle::REEF_PIRATES
};
