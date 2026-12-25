use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you put one or more time counters on a permanent you control" (CR 603.2, 122.1). However many go on, they go
/// on in one event, and it triggers once.
fn you_put_time_counters_on_a_permanent_you_control(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::CountersPut { object, kind: CounterKind::Time, by, .. }
            if *by == q.controller(source) && q.is_on_battlefield(*object) && q.controller(*object) == q.controller(source) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

static PAY_QUESTION: Question = Question::new("Pay", "pay {cost}?", "", "Pay {cost}", "Don't pay");

/// "you may pay {8}. If you do, attacking creatures get +X/+X until end of turn, where X is the number of time counters among
/// permanents you control." X is counted as the ability resolves, after the payment (CR 608.2d, 118.12, 122.1).
fn pay_to_pump_attackers_by_time_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.may_pay(g.item_asker(item, you), item.object, cost("{8}"), &PAY_QUESTION)? {
        let x: i32 = g.permanents_of(you).into_iter().map(|id| g.obj(id).counters(CounterKind::Time)).sum();
        effects::attacking_creatures_get(g, item.object, x, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::COUNTERS, you_put_time_counters_on_a_permanent_you_control),
            tokens::create_a_soldier,
            "Whenever you put one or more time counters on a permanent you control, create a 1/1 white Soldier creature token.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            pay_to_pump_attackers_by_time_counters,
            "Whenever Kate Stewart attacks, you may pay {8}. If you do, attacking creatures get +X/+X until end of turn, where X is the number of time counters among permanents you control.",
        ),
    ],
    ..oracle::KATE_STEWART
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
