use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control can't be blocked except by legendary creatures" (CR 509.1b).
fn your_creatures_cant_be_blocked_except_by_legends(q: &dyn Query, source: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
    q.controller(attacker) != q.controller(source) || q.chars(blocker).supertypes.legendary
}

pub static CARD: CardDef = CardDef {
    block_rules: &[your_creatures_cant_be_blocked_except_by_legends],
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::venture_into_the_dungeon,
            "Whenever one or more creatures you control deal combat damage to a player, venture into the dungeon.",
        )
        .sums_per_subject(),
    ],
    ..oracle::MIDNIGHT_PATHLIGHTER
};
