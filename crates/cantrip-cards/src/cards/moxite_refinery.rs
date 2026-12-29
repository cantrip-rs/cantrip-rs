use cantrip_api::pay::{chosen, PayPart, PayParts, PayRule, Take};
use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Remove X counters from an artifact or creature you control" (CR 118.3, 122.1, 107.3a): one permanent, which counters of
/// whatever kinds chosen as they are paid. X is announced up to the most counters one of them has; with X 0 nothing comes off.
static REMOVE_X_COUNTERS_FROM_ONE: PayRule = PayRule {
    takes: |q, p| {
        let mut from = chosen::permanents(q, p);
        from.retain(|&id| {
            let types = q.chars(id);
            (types.is(CardType::Artifact) || types.is(CardType::Creature)) && i64::from(q.obj(id).counters_in_all()) >= i64::from(p.n)
        });
        Take { from, rule: p.exactly(1), slots: Vec::new() }
    },
    governs: "the number of counters you remove",
    most: Some(|q, _, eligible| Some(eligible.iter().map(|&id| q.obj(id).counters_in_all() as u32).max().unwrap_or(0))),
    ..chosen::REMOVE_COUNTERS_AMONG
};

/// "Put X charge counters on target artifact." (CR 122.1)
fn charge_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(artifact) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(artifact, CounterKind::Charge, item.x as i32);
    Ok(())
}

/// "Put X +1/+1 counters on target creature." (CR 122.1)
fn plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, item.x as i32);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(charge_counters, "Put X charge counters on target artifact.").targets(&[targets::ARTIFACT]),
    mode(plus_one_counters, "Put X +1/+1 counters on target creature.").targets(&[targets::CREATURE]),
]);

const REMOVE_X: Cost = {
    let part = PayPart { x: true, ..PayPart::new(&REMOVE_X_COUNTERS_FROM_ONE, 0) };
    Cost { parts: PayParts::of(part), ..Cost::NONE }
};

pub static CARD: CardDef = CardDef {
    abilities: &[modal_ability(
        cost("{2}, {T}").and(REMOVE_X),
        &MODAL,
        "{2}, {T}, Remove X counters from an artifact or creature you control: Choose one. Activate only as a sorcery. \u{2022} Put X charge counters on target artifact. \u{2022} Put X +1/+1 counters on target creature.",
    )
    .sorcery_speed()],
    ..oracle::MOXITE_REFINERY
};
