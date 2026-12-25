use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, targets};
use cantrip_oracle as oracle;

/// "Pay 3 life for each velocity counter on this enchantment" (CR 119.4): a part of the cost, counted as it is activated (CR 601.2f,
/// 602.2b).
fn three_life_for_each_velocity_counter(q: &dyn Query, asker: &Asker, _: Costed, _: &[Target]) -> CostDelta {
    let velocity = q.obj(asker.source).counters(CounterKind::Velocity).max(0) as u32;
    CostDelta::life(u8::try_from(velocity.saturating_mul(3)).unwrap_or(u8::MAX))
}

/// "Destroy target permanent and put a velocity counter on this enchantment" (CR 701.8a, 122.1).
fn destroy_and_gain_velocity(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = targets::object(g, item, 0) {
        g.destroy(permanent);
    }
    g.add_counters(item.object, CounterKind::Velocity, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{G}")),
            "Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        ability(cost("{2}{G}"), destroy_and_gain_velocity, "{2}{G}, Pay 3 life for each velocity counter on this enchantment: Destroy target permanent and put a velocity counter on this enchantment. Activate only once each turn.")
            .cost_change(three_life_for_each_velocity_counter)
            .targets(&[targets::PERMANENT])
            .once_each_turn(),
    ],
    ..oracle::TORNADO
};
