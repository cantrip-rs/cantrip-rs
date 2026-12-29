use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    abilities: &[
        // "Whenever a creature you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each creature.
        triggered(
            when_asked(EventMask::DAMAGE, triggers::creature_you_control_deals_combat_damage_to_player),
            effects::may_draw_a_card,
            "Whenever a creature you control deals combat damage to a player, you may draw a card.",
        ),
        ability(cost("{3}{C}"), effects::target_creature_cant_be_blocked_this_turn, "{3}{C}: Target creature can't be blocked this turn.")
            .targets(&[targets::CREATURE]),
    ],
    ..oracle::DEEPFATHOM_SKULKER
};
