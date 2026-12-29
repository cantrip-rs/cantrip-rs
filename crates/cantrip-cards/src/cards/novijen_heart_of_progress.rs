use cantrip_api::*;
use cantrip_mechanics::{effects, history};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each creature that entered this turn" (CR 122.1, 400.7): every creature on the battlefield as the ability
/// resolves, under any player's control, that came onto it this turn, all of them at once (CR 608.2).
fn counter_on_each_creature_that_entered_this_turn(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let entered: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && history::entered_this_turn(g.history(), id))
        .collect();
    effects::counters_on_each(g, &entered, CounterKind::PlusOne, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{G}{U}").and(TAP),
            counter_on_each_creature_that_entered_this_turn,
            "{G}{U}, {T}: Put a +1/+1 counter on each creature that entered this turn.",
        ),
    ],
    ..oracle::NOVIJEN_HEART_OF_PROGRESS
};
