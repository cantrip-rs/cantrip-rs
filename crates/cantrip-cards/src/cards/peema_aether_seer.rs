use cantrip_api::*;
use cantrip_mechanics::{effects, greatest_power, targets, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you get an amount of {E} equal to the greatest power among creatures you control." (CR 603.6a, 107.14).
/// The power is read as the trigger resolves, this creature included; a negative greatest power gets no energy (CR 107.1b).
fn energy_equal_to_greatest_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let greatest = greatest_power::among_creatures_you_control(g, item.controller);
    g.change_energy(item.controller, greatest.max(0));
    Ok(())
}

/// "Pay {E}{E}{E}: Target creature blocks this turn if able." (CR 602.2, 107.14, 509.1c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            energy_equal_to_greatest_power,
            "When this creature enters, you get an amount of {E} (energy counters) equal to the greatest power among creatures you control.",
        ),
        ability(
            Cost::pay_energy(3),
            effects::target_creature_blocks_this_turn_if_able,
            "Pay {E}{E}{E}: Target creature blocks this turn if able.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::PEEMA_AETHER_SEER
};
