use cantrip_api::*;
use cantrip_mechanics::triggers::{YOUR_END_STEP, YOUR_UPKEEP};
use cantrip_mechanics::{dredge::dredge, effects};
use cantrip_oracle as oracle;

/// "Destroy each creature with mana value equal to the number of +1/+1 counters on this creature" (CR 701.8a, 202.3), together, this
/// creature among them. The counters are read as the ability resolves, as it last had them if it is gone (CR 608.2h).
fn destroy_matching(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::PlusOne).max(0) as u32;
    let battlefield = g.state().battlefield();
    let doomed: Vec<ObjectId> =
        battlefield.iter().copied().filter(|&id| g.chars(id).is(CardType::Creature) && g.mana_value(id) == counters).collect();
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(YOUR_UPKEEP, effects::plus_one_counter_on_this, "At the beginning of your upkeep, put a +1/+1 counter on this creature."),
        triggered(
            YOUR_END_STEP,
            destroy_matching,
            "At the beginning of your end step, destroy each creature with mana value equal to the number of +1/+1 counters on this creature.",
        ),
    ],
    replacements: &[dredge::<2>()],
    ..oracle::NECROPLASM
};
