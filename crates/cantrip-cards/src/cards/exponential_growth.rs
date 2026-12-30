use cantrip_api::*;
use cantrip_mechanics::{double, targets};
use cantrip_oracle as oracle;

/// "Until end of turn, double target creature's power X times." (CR 701.10a-c, 107.3a): one doubling after another, each
/// reading the power the one before left (the ruling), a negative power doubling downwards. A doubling that a 32-bit power can't
/// hold is not done (KI-313).
fn grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    // One sentence, one instruction (CR 608.2c): a state trigger judges it once all the doublings are done (CR 603.8).
    instruction(g, |g| {
        for _ in 0..item.x {
            if g.chars(creature).power.is_some_and(|power| power.checked_mul(2).is_none()) {
                break;
            }
            double::power(g, item.object, creature);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], grow), ..oracle::EXPONENTIAL_GROWTH };
