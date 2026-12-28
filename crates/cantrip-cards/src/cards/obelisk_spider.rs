use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Put a -1/-1 counter on that creature" (CR 608.2h, 400.7): the creature the damage was dealt to, the trigger's subject;
/// nothing if it is no longer on the battlefield as this resolves.
fn minus_one_counter_on_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object().filter(|&c| targets::permanent(g, c)) {
        g.add_counters(creature, CounterKind::MinusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
            minus_one_counter_on_that_creature,
            "Whenever this creature deals combat damage to a creature, put a -1/-1 counter on that creature.",
        ),
        triggered(
            triggers::YOU_PUT_MINUS_ONE_COUNTERS_ON_A_CREATURE,
            effects::each_opponent_loses_1_life_you_gain_1,
            "Whenever you put one or more -1/-1 counters on a creature, each opponent loses 1 life and you gain 1 life.",
        ),
    ],
    ..oracle::OBELISK_SPIDER
};
