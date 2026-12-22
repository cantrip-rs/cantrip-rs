use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Flip a coin. If you win the flip, take an extra turn after this one." (CR 705.1, 500.7). The extra turn is this spell's
/// controller's; it comes after this turn, before the next turn of the turn order.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if won {
        g.add_extra_turns(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::STITCH_IN_TIME };
