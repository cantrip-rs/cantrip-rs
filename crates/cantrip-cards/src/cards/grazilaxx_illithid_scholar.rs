use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control becomes blocked, you may return it to its owner's hand." (CR 509.1h, 603.2): one trigger
/// for each creature, asked as it resolves; a creature returned is removed from combat before combat damage (ruling
/// 2021-07-23). "Whenever one or more creatures you control deal combat damage to a player, draw a card." (CR 603.2c): one
/// trigger for each player the batch damaged.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::BECAME_BLOCKED, triggers::creature_you_control_becomes_blocked),
            effects::may_return_subject_to_hand,
            "Whenever a creature you control becomes blocked, you may return it to its owner's hand.",
        ),
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            |g, item| effects::draw(g, item, 1),
            "Whenever one or more creatures you control deal combat damage to a player, draw a card.",
        )
        .sums_per_subject(),
    ],
    ..oracle::GRAZILAXX_ILLITHID_SCHOLAR
};
