use cantrip_api::*;
use cantrip_mechanics::{crew::crew, damage_target, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "It deals damage equal to twice the number of Vehicles you control to target creature or planeswalker an opponent controls."
/// (CR 608.2h): counted as it resolves, crewed or not; the Mech is the source, as it last existed if it has left (CR 113.7a).
fn twice_the_vehicles(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vehicles = permanents_with_subtype_you_control(g, item.controller, Subtype::Vehicle) as u32;
    damage_target(g, item, 0, 2 * vehicles);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            twice_the_vehicles,
            "When this Vehicle enters, it deals damage equal to twice the number of Vehicles you control to target creature or planeswalker an opponent controls.",
        )
        .targets(&[targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS]),
        crew(4, "Crew 4"),
    ],
    ..oracle::SURGEHACKER_MECH
};
