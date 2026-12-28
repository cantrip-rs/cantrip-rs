use cantrip_api::*;
use cantrip_mechanics::{destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target Equipment. Add {G}." (CR 701.8a, 106.1a, 608.2b): the mana is added as the spell resolves, after the target is
/// destroyed; with its only target illegal the spell does nothing, so no mana is added.
fn destroy_equipment_and_add_g(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.add_mana(item.controller, Mana::G, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::EQUIPMENT], destroy_equipment_and_add_g),
    ..oracle::TURN_TO_DUST
};
