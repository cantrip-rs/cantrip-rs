use cantrip_api::*;
use cantrip_mechanics::{exchange, targets};
use cantrip_oracle as oracle;

/// "If the difference between your life total and target player's life total is 5 or less, exchange life totals with that player"
/// (CR 701.12c), both read as the spell resolves.
fn exchange_if_close(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(them) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    if (g.state().player(you).life - g.state().player(them).life).abs() <= 5 {
        exchange::life_totals(g, you, them);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], exchange_if_close), ..oracle::PSYCHIC_TRANSFER };
