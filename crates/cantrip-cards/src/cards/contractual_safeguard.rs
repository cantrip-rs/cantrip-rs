use cantrip_api::*;
use cantrip_mechanics::{choose, counters, effects, history, select};
use cantrip_oracle as oracle;

/// "Addendum - If you cast this spell during your main phase, put a shield counter on a creature you control. Choose a kind of counter on a
/// creature you control. Put a counter of that kind on each other creature you control." (CR 608.2c, 608.2d): both creatures are chosen
/// as the spell resolves, and the shield counter is there to be the kind chosen (the ruling). "Each other" is all but the creature that
/// has the counter chosen.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if history::you_cast_it_and_the_fact_held(g, item.object, item.controller) {
        counters::put_on_creature_you_control(g, item, CounterKind::Shield, 1)?;
    }
    g.end_sentence();
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let with_counters: Vec<ObjectId> = creatures.iter().copied().filter(|&id| g.obj(id).has_counters()).collect();
    let one = select::creature_permanents(select::as_many_as_can(1));
    let chosen = choose::select(g, item.controller, item.object, Purpose::Choose, with_counters, one)?;
    let Some(&chosen) = chosen.first() else { return Ok(()) };
    let Some(kind) = g.choose_counter_kind(item.controller, item.object, chosen)? else { return Ok(()) };
    g.end_sentence();
    let others: Vec<ObjectId> = creatures.into_iter().filter(|&id| id != chosen).collect();
    effects::counters_on_each(g, &others, kind, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    cast_fact: Some(history::cast_during_your_main_phase),
    ..oracle::CONTRACTUAL_SAFEGUARD
};
