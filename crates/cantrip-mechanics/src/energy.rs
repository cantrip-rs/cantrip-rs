//! Energy counters (CR 107.14) on the creatures whose attack trigger offers an optional payment of {E} for a counter or a
//! token: the Thriving creatures (Thriving Ibex, Thriving Rats, Thriving Grubs, Thriving Rhino, Thriving Turtle and Thriving
//! Skyclaw), Scrapper Champion and the Aether creatures (Aether Herder, Aether Swooper, Aether Chaser, Aether Inspector and Aether
//! Poisoner) print them as written, and Overclocked Electromancer offers the counter as combat begins.

use cantrip_api::*;
use crate::{effects, tokens};

/// "Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it." (CR 603.2, 118.12, 122.1, 107.14).
/// `N` is the amount paid (2, or 3 for Thriving Skyclaw and Overclocked Electromancer). The payment is offered only to a player who has
/// `N` and is taken as the trigger resolves; the counter goes on this creature only while it is still on the battlefield (CR 400.7), by
/// `effects::plus_one_counter_on_this`.
pub fn may_pay_energy_put_plus_one_counter_on_this<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayEnergy", "pay {cost} to put a +1/+1 counter on {subject}?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(N), &QUESTION)? {
        effects::plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

/// "Whenever this creature attacks, you may pay {E}{E}. If you do, create a 1/1 colorless Servo artifact creature token." (CR 603.2,
/// 118.12, 111.1, 107.14). `N` is the amount paid. The payment is offered only to a player who has `N` and is taken as the trigger
/// resolves; the Servo is created under the ability's controller (`tokens::create_a_servo`).
pub fn may_pay_energy_create_a_servo<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("PayEnergy", "pay {cost} to create a Servo?", "", "Pay {cost}", "Don't pay");
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(N), &QUESTION)? {
        tokens::create_a_servo(g, item)?;
    }
    Ok(())
}
