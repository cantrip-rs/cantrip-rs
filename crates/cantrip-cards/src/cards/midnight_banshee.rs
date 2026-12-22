use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on each nonblack creature" (CR 122.1, 608.2c): every creature that is not black as this resolves, whoever
/// controls it, all at once. "Nonblack" is read through the words of the Banshee's text (CR 612.2).
fn a_counter_on_each_nonblack_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let black = g.words(item.object).color(Color::Black);
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.chars(id).colors.has(black))
        .collect();
    effects::counters_on_each(g, &creatures, CounterKind::MinusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        YOUR_UPKEEP,
        a_counter_on_each_nonblack_creature,
        "At the beginning of your upkeep, put a -1/-1 counter on each nonblack creature.",
    )],
    ..oracle::MIDNIGHT_BANSHEE
};
