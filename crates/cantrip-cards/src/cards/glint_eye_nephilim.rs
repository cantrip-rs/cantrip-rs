use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Draw that many cards": as many as the combat damage it dealt to the player (CR 121.1, 603.2c).
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::draw_that_many,
            "Whenever this creature deals combat damage to a player, draw that many cards.",
        )
        .damage_amount(),
        ability(
            cost("{1}").and(discard_cards(1)),
            effects::this_gets::<1, 1>,
            "{1}, Discard a card: This creature gets +1/+1 until end of turn.",
        ),
    ],
    ..oracle::GLINT_EYE_NEPHILIM
};
