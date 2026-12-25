use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_with_a_plus_one_counter_deals_combat_damage_to_player),
        effects::may_draw_a_card,
        "Whenever a creature you control with a +1/+1 counter on it deals combat damage to a player, you may draw a card.",
    )],
    ..oracle::BRED_FOR_THE_HUNT
};
