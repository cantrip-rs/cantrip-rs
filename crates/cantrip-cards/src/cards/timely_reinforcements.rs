use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, tokens};
use cantrip_oracle as oracle;

/// "If you have less life than an opponent, you gain 6 life. If you control fewer creatures than an opponent, create three 1/1
/// white Soldier creature tokens." Both comparisons are made as the spell resolves (CR 608.2c), each against every opponent: one
/// opponent with more life is enough, and one opponent with more creatures is enough. Both clauses are independent.
fn gain_six_and_three_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let life = g.state().player(you).life;
    if opponents.iter().any(|&o| g.state().player(o).life > life) {
        g.gain_life(you, 6);
    }
    g.end_sentence();
    let creatures = creatures_you_control(g, you);
    if opponents.iter().any(|&o| creatures_you_control(g, o) > creatures) {
        tokens::create(g, you, &tokens::SOLDIER, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], gain_six_and_three_soldiers), ..oracle::TIMELY_REINFORCEMENTS };
