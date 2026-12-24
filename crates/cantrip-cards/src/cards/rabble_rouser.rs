use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, effects, targets};
use cantrip_oracle as oracle;

/// "Attacking creatures get +X/+0 until end of turn, where X is this creature's power" (CR 611.2c, 608.2h): its power as the ability
/// resolves, or as it last existed; a negative one counts as 0 (CR 107.1b).
fn attackers_get_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = targets::power_or_last_known(g, item.object).max(0);
    effects::attacking_creatures_get(g, item.object, x, 0);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bloodthirst::<1>(),
        ability(
            cost("{R}").and(TAP),
            attackers_get_its_power,
            "{R}, {T}: Attacking creatures get +X/+0 until end of turn, where X is this creature's power.",
        ),
    ],
    ..oracle::RABBLE_ROUSER
};
