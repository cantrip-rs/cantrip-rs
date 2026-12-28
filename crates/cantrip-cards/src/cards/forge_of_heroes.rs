use cantrip_api::*;
use cantrip_mechanics::{history, targets};
use cantrip_oracle as oracle;

/// "Target commander that entered this turn" (CR 115.1, 903.3, 400.7): a permanent with the card's designation, whatever its
/// types and whoever controls it, that came onto the battlefield this turn.
fn commander_that_entered_this_turn(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.obj(id).commander && history::entered_this_turn(q.history(), id))
}

/// "Put a +1/+1 counter on it if it's a creature and a loyalty counter on it if it's a planeswalker." (CR 122.1, 608.2): one
/// instruction, judged on what it is as this resolves; neither for one that is neither (the 2018-07-13 rulings).
fn counters_for_what_it_is(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(commander) = targets::object(g, item, 0) else { return Ok(()) };
    let chars = g.chars(commander);
    let mut counters = Vec::new();
    if chars.is(CardType::Creature) {
        counters.push((commander, CounterKind::PlusOne, 1));
    }
    if chars.is(CardType::Planeswalker) {
        counters.push((commander, CounterKind::Loyalty, 1));
    }
    g.add_counters_together(&counters);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            TAP,
            counters_for_what_it_is,
            "{T}: Choose target commander that entered this turn. Put a +1/+1 counter on it if it's a creature and a loyalty counter on it if it's a planeswalker.",
        )
        .targets(&[target(commander_that_entered_this_turn)]),
    ],
    ..oracle::FORGE_OF_HEROES
};
