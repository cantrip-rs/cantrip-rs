use cantrip_api::*;
use cantrip_mechanics::{effects, suspend, targets, triggers};
use cantrip_oracle as oracle;

/// "Fungal Behemoth's power and toughness are each equal to the number of +1/+1 counters on creatures you control." (CR 604.3,
/// 613.4a), those on itself among them.
fn power_and_toughness_are_plus_one_counters(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let you = q.controller(source);
    let counters: i32 = q
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| q.controller(id) == you && q.chars(id).is(CardType::Creature))
        .map(|&id| q.state().obj(id).counters(CounterKind::PlusOne) as i32)
        .sum();
    chars.power = Some(counters);
    chars.toughness = Some(counters);
}

/// "You may put a +1/+1 counter on target creature." (CR 608.2d, 122.1): asked only while the target is legal (CR 608.2b).
fn may_put_a_plus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if effects::ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, 1))? {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_are_plus_one_counters,
        "Fungal Behemoth's power and toughness are each equal to the number of +1/+1 counters on creatures you control.",
    )
    .lost_pt(0, 0)],
    abilities: &[
        suspend::x_ability(mana("{X}{G}{G}"), "Suspend X\u{2014}{X}{G}{G}. X can't be 0."),
        triggered(
            triggers::TIME_COUNTER_REMOVED_FROM_THIS_IN_EXILE,
            may_put_a_plus_one_counter,
            "Whenever a time counter is removed from this card while it's exiled, you may put a +1/+1 counter on target creature.",
        )
        .targets(&[targets::CREATURE]),
    ],
    suspend: Some(SuspendDef { count: 0, cost: mana("{X}{G}{G}") }),
    x_cant_be_zero: true,
    ..oracle::FUNGAL_BEHEMOTH
};
