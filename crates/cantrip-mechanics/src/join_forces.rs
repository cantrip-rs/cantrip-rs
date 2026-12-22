//! Join forces: "Starting with you, each player may pay any amount of mana. [Effect] X, where X is the total amount of mana paid
//! this way." Mana-Charged Dragon, Alliance of Arms, Shared Trauma, Minds Aglow and Collective Voyage print it.

use crate::players;
use cantrip_api::*;

const JOIN_FORCES: Question = Question::new(
    "JoinForces",
    "pay any amount of mana?",
    "X is the total amount of mana all players pay",
    "Pay {cost}",
    "Don't pay",
);

/// "Starting with you, each player may pay any amount of mana": the total paid. Each player still in the game, in turn order
/// from the controller of `item`, is asked once, knowing what the players before them paid (CR 101.4b); they may activate mana
/// abilities as they pay (CR 605.3a). Any amount of mana is one mana, of any type, paid any number of times, the number chosen
/// by the payer (CR 118.12, 608.2d); declining pays none.
pub fn total_mana_paid(g: &mut dyn Game, item: &StackItem) -> Result<u32, Suspend> {
    let payers: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    let mut total = 0;
    players::each_in_turn(g, &payers, |g, player| {
        total += g.may_pay_times(g.item_asker(item, player), item.object, mana("{1}"), ANY_NUMBER_OF_TIMES, &JOIN_FORCES)?;
        Ok(())
    })?;
    Ok(total)
}
