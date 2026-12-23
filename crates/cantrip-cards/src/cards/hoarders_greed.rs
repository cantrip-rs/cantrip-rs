use cantrip_api::*;
use cantrip_mechanics::clash;
use cantrip_oracle as oracle;

/// "You lose 2 life and draw two cards, then clash with an opponent. If you win, repeat this process." (CR 119.3, 121.1, 701.30):
/// again and again for as long as you win, with no choice about it. The opponent is chosen anew for each clash.
fn greed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    loop {
        g.lose_life(item.controller, 2);
        g.draw(item.controller, 2);
        if !clash::with_an_opponent(g, item)?.won {
            return Ok(());
        }
    }
}

pub static CARD: CardDef = CardDef { spell: spell(&[], greed), ..oracle::HOARDERS_GREED };
