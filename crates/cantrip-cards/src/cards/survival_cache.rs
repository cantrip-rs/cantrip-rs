use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "You gain 2 life. Then if you have more life than an opponent, draw a card." The life totals are compared after the gain (CR
/// 608.2c), and one opponent with less life than you is enough.
fn gain_two_then_draw_if_ahead(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.gain_life(you, 2);
    let state = g.state();
    if state.opponents(you).any(|opponent| state.player(opponent).life < state.player(you).life) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], gain_two_then_draw_if_ahead), rebound: true, ..oracle::SURVIVAL_CACHE };
