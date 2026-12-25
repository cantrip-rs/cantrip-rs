use cantrip_api::*;
use cantrip_mechanics::{cumulative_upkeep, cumulative_upkeep::Payment, effects, triggers};
use cantrip_oracle as oracle;

/// "Destroy each creature with mana value equal to the number of age counters on this enchantment. They can't be regenerated."
/// (CR 202.3, 701.8a), the counters as this last existed if it has left the battlefield (CR 608.2h).
fn destroy_creatures_of_its_age(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let age = g.obj(item.object).counters(CounterKind::Age).max(0) as u32;
    let creatures = effects::creatures_with_mana_value_between(g, age, age);
    g.destroy_all_no_regen(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        cumulative_upkeep!(
            Payment::Mana(mana("{1}")),
            "Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)"
        ),
        triggered(triggers::YOUR_DRAW_STEP, destroy_creatures_of_its_age, "At the beginning of your draw step, destroy each creature with mana value equal to the number of age counters on this enchantment. They can't be regenerated."),
    ],
    ..oracle::WAVE_OF_TERROR
};
