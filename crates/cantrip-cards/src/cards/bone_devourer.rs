use cantrip_api::*;
use cantrip_mechanics::{effects, history, triggers};
use cantrip_oracle as oracle;

/// "This creature enters with a number of +1/+1 counters on it equal to the number of creatures that died this turn." (CR 614.1c,
/// 700.4): counted as it enters, any player's, tokens included.
fn enters_with_a_counter_per_creature_that_died(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += history::creatures_died_this_turn(g, None) as i32;
    Ok(())
}

/// "When this creature dies, you draw X cards and you lose X life, where X is the number of +1/+1 counters on it." (CR 603.10a,
/// 608.2h): the counters it had as it last existed on the battlefield, which stay on its object after it died, the ones the
/// state-based actions would have annihilated included (CR 704.3, 704.5q; the ruling).
fn draw_and_lose_per_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::PlusOne) as u32;
    effects::draw(g, item, x)?;
    g.lose_life(item.controller, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_with_a_counter_per_creature_that_died),
    abilities: &[triggered(
        triggers::THIS_DIES,
        draw_and_lose_per_counter,
        "When this creature dies, you draw X cards and you lose X life, where X is the number of +1/+1 counters on it.",
    )],
    ..oracle::BONE_DEVOURER
};
