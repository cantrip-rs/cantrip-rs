use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "The number of +1/+1 counters you've put on creatures under your control this turn" (CR 122.6, the rulings): every +1/+1
/// counter `you` put this turn on a creature (what it was as the counters were put, those it entered with included) that you
/// controlled then, whatever has become of it since. Who controlled it then is the `from` of its first change of control
/// after, or else its controller now (its last one, if it has left).
fn counters_you_put_on_your_creatures(q: &dyn Query, you: PlayerId) -> u32 {
    let records = q.history().this_turn();
    records
        .iter()
        .enumerate()
        .filter_map(|(at, r)| {
            let Event::CountersPut { object, kind: CounterKind::PlusOne, amount, by, types, .. } = r.event else { return None };
            if by != you || !types.has(CardType::Creature) {
                return None;
            }
            let controller = records[at..]
                .iter()
                .find_map(|later| match later.event {
                    Event::ControlChanged { permanent, from, .. } if permanent == object => Some(from),
                    _ => None,
                })
                .unwrap_or_else(|| q.obj(object).controller);
            (controller == you).then_some(amount.max(0) as u32)
        })
        .sum()
}

/// "Create a 1/1 green Insect creature token for each +1/+1 counter you've put on creatures under your control this turn."
/// (CR 608.2h, 111.2): counted as this resolves, all made at once.
fn insects(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = counters_you_put_on_your_creatures(g, item.controller);
    if count > 0 {
        tokens::create(g, item.controller, &tokens::INSECT, count)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        insects,
        "At the beginning of your end step, create a 1/1 green Insect creature token for each +1/+1 counter you've put on creatures under your control this turn.",
    )],
    ..oracle::IRIDESCENT_HORNBEETLE
};

pub static EXTRA: &[&CardDef] = &[&tokens::INSECT];
