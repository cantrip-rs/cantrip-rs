use cantrip_api::pay::{chosen, PayPart, PayParts, PayRule, Take};
use cantrip_api::*;
use cantrip_mechanics::{choose, effects, targets};
use cantrip_oracle as oracle;

/// The kinds of counter that pay it.
const KINDS: [CounterKind; 2] = [CounterKind::PlusOne, CounterKind::Charge];

/// "Remove a +1/+1 counter or a charge counter from a permanent you control" (CR 118.3, 122.1): the payer chooses which of the two
/// kinds, where both are there, and then the permanent it comes off.
static REMOVE_A_PLUS_ONE_OR_CHARGE_COUNTER: PayRule = PayRule {
    takes: |q, p| {
        let held = |id: ObjectId| KINDS.iter().map(|&kind| q.obj(id).counters(kind)).sum::<i32>();
        let mut from = chosen::permanents(q, p);
        from.retain(|&id| held(id) > 0);
        Take::adding_up(from, "counters", p.n, held)
    },
    pay: |g, p, permanents| {
        let there: Vec<CounterKind> = KINDS.into_iter().filter(|&kind| permanents.iter().any(|&id| g.obj(id).counters(kind) > 0)).collect();
        let kind = match there[..] {
            [] => return Ok(None),
            [only] => only,
            _ => there[choose::one_of(g, p.payer(), p.asker.source, there.iter().map(|&kind| Label::Counter(kind)).collect())? as usize],
        };
        g.remove_counters_to_pay(p.payer(), p.asker.source, permanents, Some(kind), p.n)
    },
    words: |_, _| "Remove a +1/+1 counter or a charge counter from a permanent you control".into(),
    ..chosen::REMOVE_COUNTERS_AMONG
};

const REMOVE_ONE: Cost = Cost { parts: PayParts::of(PayPart::new(&REMOVE_A_PLUS_ONE_OR_CHARGE_COUNTER, 1)), ..Cost::NONE };

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{R}").and(REMOVE_ONE),
        effects::damage_first_target::<2>,
        "{1}{R}, Remove a +1/+1 counter or a charge counter from a permanent you control: This enchantment deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::ION_STORM
};
