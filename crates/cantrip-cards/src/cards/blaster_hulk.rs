use cantrip_api::*;
use cantrip_mechanics::{damage_divided, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyForDamage", "pay {cost} to deal 8 damage divided among up to eight targets?", "", "Pay {cost}", "Don't pay");

/// "This spell costs {1} less to cast for each {E} you've paid or lost this turn." (CR 601.2f, 107.14): every energy counter taken off
/// its caster this turn, whatever for, before this spell was cast.
fn less_for_energy_paid_or_lost_this_turn(q: &dyn Query, _: ObjectId, caster: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    let gone: u32 = q
        .history()
        .select(EventQuery::kind(EventMask::PLAYER_COUNTERS_REMOVED).this_turn().player(caster))
        .map(|record| match record.event {
            Event::PlayerCountersRemoved { kind: PlayerCounter::Energy, amount, .. } => amount,
            _ => 0,
        })
        .sum();
    CostDelta::less(gone)
}

/// "You get {E}{E}, then you may pay eight {E}. When you do, ..." (CR 118.12, 603.12)
fn get_two_energy_then_may_pay_eight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::you_get_energy::<2>(g, item)?;
    g.end_sentence();
    effects::may_pay_then_when_you_do(g, item, &CARD, Cost::pay_energy(8), &PAY)
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_energy_paid_or_lost_this_turn],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        get_two_energy_then_may_pay_eight,
        "Whenever this creature attacks, you get {E}{E}, then you may pay eight {E}. When you do, this creature deals 8 damage divided as you choose among up to eight targets.",
    )],
    // "Divided as you choose among up to eight targets" (CR 601.2d): the division is chosen with the targets.
    delayed: &[delayed_trigger(
        |g, item| {
            damage_divided(g, item);
            Ok(())
        },
        "When you do, this creature deals 8 damage divided as you choose among up to eight targets.",
    )
    .targets(&[targets::ANY.between(0, 8)])
    .divide(Divide { total: 8, reads: None })],
    ..oracle::BLASTER_HULK
};
