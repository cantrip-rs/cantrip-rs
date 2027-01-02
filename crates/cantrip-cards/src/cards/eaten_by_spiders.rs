use cantrip_api::*;
use cantrip_mechanics::{attach, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature with flying and all Equipment attached to that creature." (CR 115.1, 701.8a, 301.5c). The Equipment is
/// read as attached before anything is destroyed, and all of it is destroyed in one event with the creature.
fn destroy_creature_and_its_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let mut doomed = vec![creature];
    doomed.extend(attach::equipment_attached_to(g, creature));
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_WITH_FLYING], destroy_creature_and_its_equipment),
    ..oracle::EATEN_BY_SPIDERS
};
