use cantrip_api::*;
use cantrip_mechanics::ninjutsu::ninjutsu;
use cantrip_mechanics::{effects, lands, targets, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, your_turn};
use cantrip_oracle as oracle;

/// "Whenever this creature deals combat damage to a player, look at that player's hand." (CR 701.20e): the ability's controller
/// alone sees the hand of the player dealt the damage.
fn look_at_that_players_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.look_at(item.controller, &hand);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ninjutsu(
            mana("{1}{U}"),
            "Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)",
        ),
        triggered(DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT, look_at_that_players_hand, "Whenever this creature deals combat damage to a player, look at that player's hand."),
        ability(cost("{1}{U}"), effects::return_first_target_to_hand, "{1}{U}: Return target Ninja you control to its owner's hand. Activate only during your turn.")
            .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Ninja) }>)])
            .condition(your_turn),
    ],
    ..oracle::WALKER_OF_SECRET_WAYS
};
