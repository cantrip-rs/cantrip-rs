use cantrip_api::*;
use cantrip_mechanics::{effects, pump, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more other creatures you control with base power and toughness 1/1 enter" (CR 603.2c, 208.4b): asked of each
/// entering creature. One that is another creature than Bess, this player's, and has base power and toughness 1/1 counts; the
/// ability triggers once for the batch, so the effect does not depend on which one was kept.
fn another_one_one_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    if *new == me.source || !to.is(ZoneKind::Battlefield) || q.controller(*new) != me.controller {
        return None;
    }
    if !q.chars(*new).is(CardType::Creature) || !q.chars(*new).has_base_power_and_toughness(1, 1) {
        return None;
    }
    Fired::about(Target::Object(*new))
}

/// "Each other creature you control with base power and toughness 1/1 gets +X/+X until end of turn, where X is the number of
/// +1/+1 counters on Bess" (CR 608.2h, 611.2): X is counted as the ability resolves, from the counters Bess
/// last had if Bess has left the battlefield, and the creatures are those then on the battlefield, Bess excluded.
fn grow_by_its_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters(CounterKind::PlusOne);
    let others: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature) && g.chars(id).has_base_power_and_toughness(1, 1))
        .collect();
    instruction(g, |g| {
        for &id in &others {
            pump(g, item.object, id, x, x);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_one_one_enters),
            effects::plus_one_counter_on_this,
            "Whenever one or more other creatures you control with base power and toughness 1/1 enter, put a +1/+1 counter on Bess.",
        )
        .once_per_batch(),
        triggered(
            triggers::THIS_ATTACKS,
            grow_by_its_counters,
            "Whenever Bess attacks, each other creature you control with base power and toughness 1/1 gets +X/+X until end of turn, where X is the number of +1/+1 counters on Bess.",
        ),
    ],
    ..oracle::BESS_SOUL_NOURISHER
};
