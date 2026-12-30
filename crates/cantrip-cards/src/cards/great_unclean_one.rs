use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Each opponent loses 2 life. Then for each opponent who has less life than you, create a 1/3 black Demon creature token named
/// Plaguebearer of Nurgle." (CR 119.3, 608.2c, 111.4): the life totals are compared after the loss, and the tokens are created together.
fn drain_then_a_plaguebearer_for_each_opponent_behind(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.each_opponent_loses_life(you, 2);
    g.end_sentence();
    let yours = g.state().player(you).life;
    let behind = g.state().opponents(you).filter(|&opponent| g.state().player(opponent).life < yours).count();
    tokens::create(g, you, &tokens::PLAGUEBEARER_OF_NURGLE, behind as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        drain_then_a_plaguebearer_for_each_opponent_behind,
        "Reverberating Summons — At the beginning of your end step, each opponent loses 2 life. Then for each opponent who has less life than you, create a 1/3 black Demon creature token named Plaguebearer of Nurgle.",
    )],
    ..oracle::GREAT_UNCLEAN_ONE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLAGUEBEARER_OF_NURGLE];
