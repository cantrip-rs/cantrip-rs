use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
        effects::that_player_discards_a_card,
        "Whenever a creature you control deals combat damage to a player, that player discards a card.",
    )],
    ..oracle::LARCENY
};
