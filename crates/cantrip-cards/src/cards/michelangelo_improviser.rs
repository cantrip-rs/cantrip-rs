use cantrip_api::*;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER;
use cantrip_mechanics::{hand, sneak};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        hand::may_put_a_creature_card_and_or_a_land_card_onto_battlefield,
        "Whenever Michelangelo deals combat damage to a player, you may put a creature card and/or a land card from your hand onto the battlefield.",
    )],
    ways: &[sneak::way(mana("{2}{G}{G}"), "Sneak {2}{G}{G}")],
    ..oracle::MICHELANGELO_IMPROVISER
};
