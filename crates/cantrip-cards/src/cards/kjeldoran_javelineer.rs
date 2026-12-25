use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, targets};
use cantrip_oracle as oracle;

/// "This creature deals damage equal to the number of age counters on it to target attacking or blocking creature" (CR 120.1): counted
/// as the ability resolves, as it last existed on the battlefield if it has left (CR 608.2h).
fn damage_for_each_age_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let age = g.obj(item.object).counters(CounterKind::Age).max(0) as u32;
    g.damage(item.object, Target::Object(creature), age);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        ability(TAP, damage_for_each_age_counter, "{T}: This creature deals damage equal to the number of age counters on it to target attacking or blocking creature.").targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE]),
    ],
    ..oracle::KJELDORAN_JAVELINEER
};
