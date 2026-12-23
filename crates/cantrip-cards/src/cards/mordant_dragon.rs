use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may have it deal that much damage to target creature that player controls." The amount is the combat damage this creature
/// dealt to the player (CR 510.2). The choice is made as the ability resolves (CR 608.2d); declining deals nothing.
fn may_deal_that_much_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_have_this_deal_damage_to_target(g, item, item.matched_damage_amount())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}{R}"), effects::this_gets::<1, 0>, "{1}{R}: This creature gets +1/+0 until end of turn."),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            may_deal_that_much_to_that_creature,
            "Whenever this creature deals combat damage to a player, you may have it deal that much damage to target creature that player controls.",
        )
        .targets(&[target(targets::creature_that_player_controls)])
        .damage_amount(),
    ],
    ..oracle::MORDANT_DRAGON
};
