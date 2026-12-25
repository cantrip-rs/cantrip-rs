use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
        effects::untap_your_creatures_and_add_a_combat_phase,
        "Whenever this creature deals combat damage to a player, untap each creature you control. After this phase, there is an additional combat phase.",
    )],
    attack_rules: &[combat::this_cant_attack_a_player_it_attacked_this_turn],
    ..oracle::PORT_RAZER
};
