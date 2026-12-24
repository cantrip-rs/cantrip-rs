use cantrip_api::*;
use cantrip_mechanics::{combat, effects, triggers};
use cantrip_oracle as oracle;

/// "This creature can't be blocked by green creatures" (CR 509.1b): a restriction on the blockers it may have.
/// "Whenever this creature deals damage to an opponent, you may draw a card. If you do, discard a card" (CR 120.2, 603.2, 118.12,
/// 121.1, 701.9): the damage counts whether it is combat damage or not; the discard follows the draw the player chose.
/// "{1}{U}: This creature gets +2/-2 until end of turn" (CR 611.2a).
pub static CARD: CardDef = CardDef {
    block_rules: &[combat::cant_be_blocked_by_color::<{ Color::Green as u8 }>],
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_opponent),
            effects::may_draw_then_discard,
            "Whenever this creature deals damage to an opponent, you may draw a card. If you do, discard a card.",
        ),
        ability(cost("{1}{U}"), effects::this_gets::<2, -2>, "{1}{U}: This creature gets +2/-2 until end of turn."),
    ],
    ..oracle::SURGE_MARE
};
