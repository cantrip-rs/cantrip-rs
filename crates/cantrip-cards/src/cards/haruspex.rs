use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Add X mana of any one color" (CR 106.1b, 107.3a): X is the number of +1/+1 counters removed as the cost.
fn add_x(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let x = g.mana_ability_x().unwrap_or(0);
    g.add_mana(asker.controller, color.mana(), x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ANOTHER_CREATURE_DIES,
            effects::plus_one_counter_on_this,
            "Rapacious Hunger \u{2014} Whenever another creature dies, put a +1/+1 counter on this creature.",
        ),
        mana_ability(
            TAP.and(remove_any_number_of_counters(CounterKind::PlusOne)),
            add_by(add_x).choose_color(),
            "Devouring Monster \u{2014} {T}, Remove X +1/+1 counters from this creature: Add X mana of any one color.",
        )
        .x_is_mana_amount(),
    ],
    ..oracle::HARUSPEX
};
