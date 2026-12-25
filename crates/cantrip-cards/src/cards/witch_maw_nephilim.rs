use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "You may put two +1/+1 counters on this creature" (CR 122.1, 608.2d).
fn may_put_two_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::PutCounters(CounterKind::PlusOne, 2))? {
        g.add_counters(item.object, CounterKind::PlusOne, 2);
    }
    Ok(())
}

/// "It gains trample until end of turn if its power is 10 or greater": the "if" does not follow the trigger event, so it is no
/// condition on the trigger (CR 603.4) and is read once, as the ability resolves (CR 608.2c).
fn gains_trample_if_power_10(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if targets::power_or_last_known(g, item.object) >= 10 {
        effects::this_gains_until_end_of_turn(g, item, Keyword::Trample)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_CAST_A_SPELL,
            may_put_two_counters_on_this,
            "Whenever you cast a spell, you may put two +1/+1 counters on this creature.",
        ),
        triggered(
            triggers::THIS_ATTACKS,
            gains_trample_if_power_10,
            "Whenever this creature attacks, it gains trample until end of turn if its power is 10 or greater.",
        ),
    ],
    ..oracle::WITCH_MAW_NEPHILIM
};
