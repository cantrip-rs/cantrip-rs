use cantrip_api::*;
use cantrip_mechanics::{effects, evolve, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        evolve::EVOLVE,
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_with_a_counter_deals_combat_damage_to_player),
            effects::draw_a_card,
            "Whenever a creature you control with a counter on it deals combat damage to a player, draw a card.",
        ),
    ],
    ..oracle::RAY_FILLET_WAVE_WARRIOR
};
