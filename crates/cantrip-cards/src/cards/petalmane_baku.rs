use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Add X mana of any one color" (CR 106.1b, 107.3a): X is the ki counters removed.
fn add_x(g: &mut dyn Game, asker: &Asker, color: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = color else { return Ok(()) };
    let x = g.mana_ability_x().unwrap_or(0);
    g.add_mana(asker.controller, color.mana(), x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::SPIRIT_OR_ARCANE_SPELL_YOU_CAST,
            effects::may_put_a_counter_on_this::<{ CounterKind::Ki as usize }>,
            "Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.",
        ),
        mana_ability(
            cost("{1}").and(remove_any_number_of_counters(CounterKind::Ki)),
            add_by(add_x).choose_color(),
            "{1}, Remove X ki counters from this creature: Add X mana of any one color.",
        )
        .x_is_mana_amount(),
    ],
    ..oracle::PETALMANE_BAKU
};
