use cantrip_api::*;
use cantrip_mechanics::time_travel::time_travel;
use cantrip_oracle as oracle;

/// "This artifact enters tapped with a time counter on it." (CR 614.1c, 122.6).
fn enters_tapped_with_a_time_counter(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.tapped = true;
    entering.counters[CounterKind::Time as usize] += 1;
    Ok(())
}

/// "Add an amount of {C} equal to the number of time counters on this artifact." (CR 605.1a, 106.1b): none if it has none.
fn add_colorless_per_time_counter(g: &mut dyn Game, asker: &Asker, _: Option<Color>) -> Result<(), Suspend> {
    let counters = g.obj(asker.source).counters(CounterKind::Time);
    g.add_mana(asker.controller, Mana::C, counters as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_tapped_with_a_time_counter),
    abilities: &[
        mana_ability(TAP, add(Mana::C).by(add_colorless_per_time_counter), "{T}: Add an amount of {C} equal to the number of time counters on this artifact."),
        ability(cost("{4}, {T}"), time_travel, "{4}, {T}: Time travel. Activate only as a sorcery.").sorcery_speed(),
    ],
    ..oracle::ROTATING_FIREPLACE
};
