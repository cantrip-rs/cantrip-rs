use cantrip_api::*;
use cantrip_mechanics::creatures_you_control;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::THIS_ENTERS_OR_ATTACKS;
use cantrip_oracle as oracle;

/// The count is read as the trigger resolves, this creature included, and the counters are gained at once (CR 608.2h).
fn get_energy_for_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = creatures_you_control(g, item.controller);
    g.change_energy(item.controller, count as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS_OR_ATTACKS,
            get_energy_for_each_creature_you_control,
            "Whenever this creature enters or attacks, you get {E} (an energy counter) for each creature you control.",
        ),
        ability(Cost::pay_energy(1), effects::this_gets::<1, 1>, "Pay {E}: This creature gets +1/+1 until end of turn."),
    ],
    ..oracle::AETHERWIND_BASKER
};
