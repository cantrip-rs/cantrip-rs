use cantrip_api::*;
use cantrip_mechanics::effects::{counters_on_self, destroy_nonland_permanents_with_mana_value_at_most, sacrifice_self};
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Untap target creature you control. It phases out until The Moment leaves the battlefield" (CR 610.4): untapped first, then
/// phased out for as long as this artifact stays on the battlefield; it phases in once this has left.
fn untap_and_phase_out_until_this_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.untap(creature);
    g.phase_out_until_leaves(creature, item.object, false);
    Ok(())
}

/// "Destroy each nonland permanent with mana value less than or equal to the number of time counters on The Moment. Then sacrifice
/// The Moment." The counters are read as the ability resolves (CR 608.2h); The Moment itself is destroyed too if its own mana value
/// is within that number, and then it is not sacrificed again (CR 701.21a).
fn destroy_by_time_counters_then_sacrifice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let limit = g.obj(item.object).counters(CounterKind::Time).max(0) as u32;
    destroy_nonland_permanents_with_mana_value_at_most(g, limit);
    if is_live(g, item.object) {
        sacrifice_self(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOUR_UPKEEP, counters_on_self::<{ CounterKind::Time as usize }, 1>, "At the beginning of your upkeep, put a time counter on The Moment."),
        ability(cost("{2}").and(TAP), untap_and_phase_out_until_this_leaves, "{2}, {T}: Untap target creature you control. It phases out until The Moment leaves the battlefield.")
            .targets(&[targets::CREATURE_YOU_CONTROL]),
        ability(cost("{3}").and(TAP), destroy_by_time_counters_then_sacrifice, "{3}, {T}: Destroy each nonland permanent with mana value less than or equal to the number of time counters on The Moment. Then sacrifice The Moment. Activate only as a sorcery.")
            .sorcery_speed(),
    ],
    ..oracle::THE_MOMENT
};
