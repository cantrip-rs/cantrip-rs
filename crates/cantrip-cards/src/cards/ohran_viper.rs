use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, triggers};
use cantrip_oracle as oracle;

/// Ohran Viper: its combat-damage-to-a-creature trigger sets up the delayed "destroy that creature at end of combat" (CR 603.7),
/// and its combat-damage-to-a-player trigger asks "you may draw a card" as it resolves (CR 510.2, 121.1).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            delayed::destroy_that_creature_at_end_of_combat,
            "Whenever this creature deals combat damage to a creature, destroy that creature at end of combat.",
        ),
        triggered(triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER, effects::may_draw_a_card, "Whenever this creature deals combat damage to a player, you may draw a card."),
    ],
    delayed: &[delayed::DESTROY_THAT_CREATURE_AT_END_OF_COMBAT],
    ..oracle::OHRAN_VIPER
};
