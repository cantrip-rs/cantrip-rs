use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const PAY: Question = Question::new("PayEnergyForCounters", "pay {cost} to put a +1/+1 counter on each creature you control?", "", "Pay {cost}", "Don't pay");

/// "Each creature attacking you" (CR 506.4, 508.1b): the attacking creatures whose attack is on the player, not on a planeswalker they
/// control or a battle they protect.
fn creatures_attacking(q: &dyn Query, player: PlayerId) -> u32 {
    q.state().attackers.iter().filter(|a| a.target == Target::Player(player)).count() as u32
}

fn less_for_creatures_attacking_you(q: &dyn Query, _: ObjectId, caster: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(creatures_attacking(q, caster))
}

/// "You get {E} for each creature attacking you": counted as this resolves (CR 608.2h).
fn energy_for_creatures_attacking_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attacking = creatures_attacking(&*g, item.controller);
    g.change_energy(item.controller, attacking as i32);
    Ok(())
}

/// "You may pay {E}{E}{E}. If you do, put a +1/+1 counter on each creature you control." (CR 118.12, 107.14)
fn may_pay_for_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, Cost::pay_energy(3), &PAY)? {
        effects::plus_one_counter_on_each_creature_you_control(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_creatures_attacking_you],
    abilities: &[
        triggered(triggers::THIS_ENTERS, energy_for_creatures_attacking_you, "When this creature enters, you get {E} for each creature attacking you."),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            may_pay_for_counters,
            "At the beginning of combat on your turn, you may pay {E}{E}{E}. If you do, put a +1/+1 counter on each creature you control.",
        ),
    ],
    ..oracle::SENTRY_BOT
};
