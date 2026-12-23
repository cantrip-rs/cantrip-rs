use cantrip_api::*;
use cantrip_mechanics::{effects, select, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your upkeep, you may sacrifice a creature. If you do, put a +1/+1 counter on Crovax. If you don't, remove a
/// +1/+1 counter from Crovax." (CR 701.21a, 608.2c, 122.1): any one creature you control, which may be Crovax, whose counter then has
/// nowhere to go (CR 400.7). Not sacrificing, by choice or with no creature, removes a counter if there is one.
fn sacrifice_a_creature_to_grow_or_shrink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, select::creature_permanents(select::up_to(1)))?;
    if sacrificed.is_empty() {
        effects::remove_a_counter_from_this::<{ CounterKind::PlusOne as usize }>(g, item)?;
    } else {
        effects::plus_one_counter_on_this(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_plus_one_counters::<4>),
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            sacrifice_a_creature_to_grow_or_shrink,
            "At the beginning of your upkeep, you may sacrifice a creature. If you do, put a +1/+1 counter on Crovax. If you don't, remove a +1/+1 counter from Crovax.",
        ),
        ability(cost("{B}"), effects::this_gains_flying, "{B}: Crovax gains flying until end of turn."),
    ],
    ..oracle::CROVAX_THE_CURSED
};
