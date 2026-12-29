use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyToKeep", "pay {cost}, or sacrifice {subject}?", "", "Pay {cost}", "Sacrifice it");

/// "Other target nontoken creature you control" (CR 115.1, 111.1).
fn other_nontoken_creature_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::other_creature_you_control_filter(q, asker, t) && t.object().is_some_and(|id| !q.obj(id).token)
}

/// "Create a tapped and attacking token that's a copy of up to one other target nontoken creature you control. You get {E}{E}. At the
/// beginning of the next end step, sacrifice that token unless ..." (CR 707.2, 508.4, 603.7): with no target there is no token and no
/// delayed ability, and the energy is gotten all the same.
fn attacking_copy_and_two_energy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut tokens = Vec::new();
    if let Some(creature) = targets::object(g, item, 0) {
        let values = g.copiable_values(creature);
        tokens = g.create_token_copies_attacking(values, item.controller, 1, true, None)?;
    }
    g.end_sentence();
    effects::you_get_energy::<2>(g, item)?;
    g.end_sentence();
    if !tokens.is_empty() {
        delayed::at_next_end_step_about(g, item, 0, &tokens);
    }
    Ok(())
}

/// "Sacrifice that token unless you pay an amount of {E} equal to its mana value." (CR 118.12a, 107.14, 202.3): asked of a token still on the
/// battlefield, its mana value as this resolves. One of mana value 0 may be kept for no counters (CR 118.5). Where a replacement effect made
/// more tokens (Doubling Season), each is asked about, and those not paid for are sacrificed together.
fn pay_its_mana_value_or_sacrifice_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut unpaid = g.event_objects(item).to_vec();
    unpaid.retain(|&token| targets::permanent(&*g, token));
    for token in unpaid.clone() {
        let amount = g.mana_value(token);
        if g.may_pay(g.item_asker(item, item.controller), token, Cost::pay_energy(amount), &PAY)? {
            unpaid.retain(|&other| other != token);
        }
    }
    g.sacrifice(item.controller, &unpaid);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        attacking_copy_and_two_energy,
        "Whenever Satya attacks, create a tapped and attacking token that's a copy of up to one other target nontoken creature you control. You get {E}{E} (two energy counters). At the beginning of the next end step, sacrifice that token unless you pay an amount of {E} equal to its mana value.",
    )
    .targets(&[up_to_one(other_nontoken_creature_you_control)])],
    delayed: &[delayed_trigger(
        pay_its_mana_value_or_sacrifice_it,
        "At the beginning of the next end step, sacrifice that token unless you pay an amount of {E} equal to its mana value.",
    )],
    ..oracle::SATYA_AETHERFLUX_GENIUS
};
