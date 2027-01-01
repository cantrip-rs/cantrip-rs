use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "You may put a +1/+1 counter on a creature. Then choose odd or even. Return each creature with power of the chosen quality to
/// its owner's hand. (Zero is even.)" (CR 608.2d, 122.1): the creature is any creature, no target, and one that can't have the
/// counter is not offered (CR 101.2). The quality is chosen after the counter is on, and the creatures of that power, any
/// player's, leave together (the ruling).
fn counter_then_return_by_parity(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let can_take: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && !g.counters_banned(id, g.controller(id), CounterKind::PlusOne))
        .collect();
    for creature in choose::cards(g, you, item.object, Purpose::PutCounters(CounterKind::PlusOne, 1), can_take, 1, true)? {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    g.end_sentence();
    let me = g.card_id(&CARD);
    let odd = choose::odd_or_even(g, you, item.object, me)?;
    let returned: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && (chars.power.unwrap_or(0) % 2 != 0) == odd
        })
        .collect();
    g.return_to_hand(&returned);
    Ok(())
}

pub static CARD: CardDef = CardDef { labels: choose::ODD_OR_EVEN, spell: spell(&[], counter_then_return_by_parity), ..oracle::ZIMONES_HYPOTHESIS };
