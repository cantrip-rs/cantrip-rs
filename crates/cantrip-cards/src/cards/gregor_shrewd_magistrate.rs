use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::draw_cards_equal_to_this_power,
        "Whenever Gregor, Shrewd Magistrate deals combat damage to a player, draw cards equal to its power.",
    )],
    ..oracle::GREGOR_SHREWD_MAGISTRATE
};
