use cantrip_api::*;
use cantrip_mechanics::{choose, triggers};
use cantrip_oracle as oracle;

/// "Put a wage counter on this creature. You may pay {2} for each wage counter on it. If you don't, remove all wage counters from
/// this creature and an opponent gains control of it" (CR 118.12, 608.2c): the price counts the new counter and is paid whole or
/// not at all. Which opponent is its controller's choice, made only once they haven't paid (CR 608.2d).
fn put_a_wage_counter_then_pay_or_give_it_away(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost}?", "If you don't, remove all wage counters from {subject} and an opponent gains control of it", "Pay {cost}", "Don't pay").no_default();
    let me = item.object;
    if !is_live(g, me) {
        return Ok(());
    }
    g.add_counters(me, CounterKind::Wage, 1);
    g.end_sentence();
    let wages = g.obj(me).counters(CounterKind::Wage);
    if g.may_pay(g.item_asker(item, item.controller), me, Cost::mana(generic(2 * wages as u32)), &QUESTION)? {
        return Ok(());
    }
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let new_controller = choose::player_about(g, item.controller, me, opponents, "GainControlOf", me)?;
    g.remove_counters(me, CounterKind::Wage, wages);
    if let Some(new_controller) = new_controller {
        g.gain_control(me, me, new_controller, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        put_a_wage_counter_then_pay_or_give_it_away,
        "At the beginning of your upkeep, put a wage counter on this creature. You may pay {2} for each wage counter on it. If you don't, remove all wage counters from this creature and an opponent gains control of it.",
    )],
    ..oracle::ROGUE_SKYCAPTAIN
};
