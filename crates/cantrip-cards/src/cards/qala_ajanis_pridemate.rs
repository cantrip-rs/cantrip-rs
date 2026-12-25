use cantrip_api::*;
use cantrip_mechanics::{effects, pump, triggers::{THIS_ATTACKS, YOU_GAIN_LIFE}};
use cantrip_oracle as oracle;

/// "Whenever Qala attacks, other attacking creatures you control get +X/+0 until end of turn, where X is the number of counters on
/// Qala": X is counted as the ability resolves, every kind of counter; the creatures are those attacking as it resolves.
fn other_attacking_creatures_get_x_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.obj(item.object).counters_in_all();
    let others: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| id != item.object && g.is_attacking(id) && g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for id in others {
            pump(g, item.object, id, x, 0);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ATTACKS, other_attacking_creatures_get_x_power, "Whenever Qala attacks, other attacking creatures you control get +X/+0 until end of turn, where X is the number of counters on Qala."),
        triggered(YOU_GAIN_LIFE, effects::plus_one_counter_on_this, "Whenever you gain life, put a +1/+1 counter on Qala."),
        ability(cost("{3}{W}"), effects::gain_one_life, "{3}{W}: You gain 1 life."),
    ],
    ..oracle::QALA_AJANIS_PRIDEMATE
};
