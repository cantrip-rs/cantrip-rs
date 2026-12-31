use cantrip_api::*;
use cantrip_mechanics::{combat, dethrone, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player or dies" (CR 510.2, 700.4): one ability with two events (CR 603.2).
fn this_deals_combat_damage_to_a_player_or_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::deals_combat_damage_to_player(q, source, event).or_else(|| triggers::this_dies(q, source, event))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        dethrone::TRIGGER,
        triggered(
            when(EventMask(EventMask::DAMAGE.0 | EventMask::ZONE_CHANGE.0), this_deals_combat_damage_to_a_player_or_dies),
            effects::proliferate,
            "Whenever this creature deals combat damage to a player or dies, proliferate.",
        ),
    ],
    block_rules: &[combat::power_two_or_less_cant_block],
    ..oracle::PARK_HEIGHTS_MAVERICK
};
