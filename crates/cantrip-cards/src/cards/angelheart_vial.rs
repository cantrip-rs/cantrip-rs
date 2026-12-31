use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("PutChargeCounters", "put charge counters on this artifact?", "", "Put counters", "Don't put");

/// "Whenever you're dealt damage, you may put that many charge counters on this artifact." (CR 603.2, 122.1, 608.2c): the
/// counters are put only if the controller says yes, and the number is the damage dealt to that player.
fn may_put_that_many_charge_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    g.add_counters(item.object, CounterKind::Charge, item.matched_damage_amount() as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_ARE_DEALT_DAMAGE, may_put_that_many_charge_counters, "Whenever you're dealt damage, you may put that many charge counters on this artifact.")
            .damage_amount(),
        ability(
            cost("{2}").and(TAP).and(remove_counters(CounterKind::Charge, 4)),
            effects::gain_life_then_draw::<2, 1>,
            "{2}, {T}, Remove four charge counters from this artifact: You gain 2 life and draw a card.",
        ),
    ],
    ..oracle::ANGELHEART_VIAL
};
