use cantrip_api::*;
use cantrip_mechanics::{statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control with counters on them have trample." Counters of every kind count (CR 122.1, 613.1f, 702.19).
fn your_creatures_with_any_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_creatures(q, source, affected, so_far) && q.state().obj(affected).has_counters()
}

/// "Put X +1/+1 counters on Nev" (CR 107.3, 122.1): X is the spell's (the trigger's subject) as the ability resolves, its X on
/// the stack or as it last was there once it has left (CR 608.2h). Nothing if Nev has left, and no counters for an X of 0.
fn put_x_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let x = targets::spell_or_last_known(g, spell).map_or(0, |i| i.x);
    g.add_counters(item.object, CounterKind::PlusOne, x as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_YOUR_FIRST_SPELL_WITH_X,
        put_x_counters_on_this,
        "Whenever you cast your first spell with {X} in its mana cost each turn, put X +1/+1 counters on Nev.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        your_creatures_with_any_counters,
        statics::have_trample,
        "Creatures you control with counters on them have trample.",
    )],
    ..oracle::NEV_THE_PRACTICAL_DEAN
};
