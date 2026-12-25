use cantrip_api::*;
use cantrip_mechanics::{choose, library, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on that creature and a plan counter on this enchantment" (CR 122.6): each goes only on the very object that
/// connived or triggered, if it is still on the battlefield (CR 400.7), and one of them being gone stops nothing for the other.
fn grow_and_plan(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut counters = vec![(item.object, CounterKind::Plan, 1)];
    counters.extend(item.subject.object().map(|creature| (creature, CounterKind::PlusOne, 1)));
    g.add_counters_together(&counters);
    Ok(())
}

/// "Sacrifice it. If you do, exile the top four cards of your library. You may cast any number of spells from among them without
/// paying their mana costs. Put the rest into your hand." All in the one ability (CR 608.2c): nothing more is done if the
/// enchantment could not be sacrificed. The cards that reached exile are offered one at a time and cast as this resolves (CR 608.2g,
/// 118.9), so none of them can wait; those still there afterward, lands among them, go to the hand.
fn sacrifice_and_cast_from_the_top_four(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.sacrifice(you, &[item.object]).is_empty() {
        return Ok(());
    }
    g.end_sentence();
    let top = top_of_library(g, you, 4);
    let moved = g.exile_all(&top);
    let exiled = library::still_exiled(g, &moved);
    choose::cast_any_number_free(g, you, item.object, &exiled)?;
    let rest = library::still_exiled(g, &exiled);
    g.return_to_hand(&rest);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_YOU_CONTROL_CONNIVES,
            grow_and_plan,
            "Whenever a creature you control connives, put a +1/+1 counter on that creature and a plan counter on this enchantment.",
        ),
        triggered(
            when_asked(EventMask::COUNTERS, triggers::nth_counter_put_on_this::<{ CounterKind::Plan as u8 }, 6>),
            sacrifice_and_cast_from_the_top_four,
            "When the sixth plan counter is put on this enchantment, sacrifice it. If you do, exile the top four cards of your library. You may cast any number of spells from among them without paying their mana costs. Put the rest into your hand.",
        ),
    ],
    ..oracle::GLORIOUS_PURPOSE
};
