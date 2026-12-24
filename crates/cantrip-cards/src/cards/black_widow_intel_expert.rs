use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever Black Widow deals combat damage to an opponent" (CR 510.2, 603.2): only combat damage to an opponent
        // of its controller, not to a planeswalker or a creature.
        triggered(
            when(EventMask::DAMAGE, triggers::deals_combat_damage_to_an_opponent),
            |g, item| effects::you_and_that_player_each_draw(g, item, 2),
            "Whenever Black Widow deals combat damage to an opponent, you and that player each draw two cards.",
        ),
    ],
    ..oracle::BLACK_WIDOW_INTEL_EXPERT
};
