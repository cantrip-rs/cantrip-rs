use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
        effects::that_player_discards_hand_then_draws_that_many,
        "Whenever this creature deals damage to a player, that player discards all the cards in their hand, then draws that many cards.",
    )],
    ..oracle::BARBED_SHOCKER
};
