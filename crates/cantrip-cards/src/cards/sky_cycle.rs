use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{damage_target, targets, triggers};
use cantrip_oracle as oracle;

/// "When this Vehicle enters, it deals X damage to up to one target creature, where X is twice the number of Vehicles you control"
/// (CR 603.2, 120.3, 107.3): X is counted as the ability resolves, this Vehicle among them; with no target, or an illegal one,
/// nothing happens (CR 608.2b).
fn damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let vehicles = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).has_subtype(Subtype::Vehicle)).count() as u32;
    damage_target(g, item, 0, 2 * vehicles);
    Ok(())
}

/// Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            damage,
            "When this Vehicle enters, it deals X damage to up to one target creature, where X is twice the number of Vehicles you control.",
        )
        .targets(&[targets::CREATURE.optional()]),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::SKY_CYCLE
};
