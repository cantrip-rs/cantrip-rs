use cantrip_api::*;
use cantrip_mechanics::{counters, history, triggers};
use cantrip_oracle as oracle;

/// "... you gain that much life and distribute that many +1/+1 counters among any number of creatures you control." The number is
/// the creatures that died this turn as the ability resolves (CR 608.2h, 700.4), counted once so that the life and the counters
/// match. The counters are divided as the ability resolves (CR 608.2d): its controller decides, one at a time, among the creatures
/// they control, and may choose none of them (CR 107.1c); nothing is targeted (the rulings of Feast of the Victorious Dead).
fn gain_life_and_distribute_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = history::creatures_died_this_turn(g, None);
    g.gain_life(item.controller, i32::try_from(count).unwrap_or(i32::MAX));
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let puts = counters::choose_shares_among_any_number(g, item.controller, item.object, &creatures, CounterKind::PlusOne, u32::try_from(count).unwrap_or(u32::MAX))?;
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        gain_life_and_distribute_counters,
        "At the beginning of your end step, if one or more creatures died this turn, you gain that much life and distribute that many +1/+1 counters among any number of creatures you control.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::FEAST_OF_THE_VICTORIOUS_DEAD
};
