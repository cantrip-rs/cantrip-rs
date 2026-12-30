use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, effects, targets};
use cantrip_oracle as oracle;

/// "{T}: Add one mana of any color. Put a pressure counter on this artifact." (CR 605.3a, 106.3, 122.1): the mana is added first, then the
/// counter goes on, the way the text reads.
fn add_one_mana_of_any_color_and_a_pressure_counter(g: &mut dyn Game, asker: &Asker, chosen: Option<Color>) -> Result<(), Suspend> {
    let Some(color) = chosen else { return Ok(()) };
    g.add_mana(asker.controller, color.mana(), 1);
    g.add_counters(asker.source, CounterKind::Pressure, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(
            TAP,
            add_by(add_one_mana_of_any_color_and_a_pressure_counter).choose_color().colors(ColorSet(31)).yields_any(1),
            "{T}: Add one mana of any color. Put a pressure counter on this artifact.",
        ),
        ability(
            cost("{8}").and(TAP).and(SACRIFICE_THIS),
            effects::damage_first_target::<20>,
            "{8}, {T}, Sacrifice this artifact: It deals 20 damage to target creature. This ability costs {1} less to activate for each pressure counter on this artifact. Activate only as a sorcery.",
        )
        .targets(&[targets::CREATURE])
        .sorcery_speed()
        .cost_change(cost_reduction::ability_cheaper_per_counter_on_this::<{ CounterKind::Pressure as usize }>),
    ],
    ..oracle::EXPLODING_BARREL
};
