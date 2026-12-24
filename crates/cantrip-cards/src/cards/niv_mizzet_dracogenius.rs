use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever Niv-Mizzet deals damage to a player, you may draw a card" (CR 120.2, 603.2, 121.1): damage to a player (the player the
/// subject), combat or not; damage of 0 is not dealt.
/// "{U}{R}: Niv-Mizzet deals 1 damage to any target" (CR 120.2b, 115.1): the shared one-damage ability with an any-target slot.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, triggers::this_deals_damage_to_a_player),
            effects::may_draw_a_card,
            "Whenever Niv-Mizzet deals damage to a player, you may draw a card.",
        ),
        ability(cost("{U}{R}"), effects::damage_first_target::<1>, "{U}{R}: Niv-Mizzet deals 1 damage to any target.")
            .targets(&[targets::ANY]),
    ],
    ..oracle::NIV_MIZZET_DRACOGENIUS
};
