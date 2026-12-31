use cantrip_api::*;
use cantrip_mechanics::{damage_target, destroy_target, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Into the Maw of Hell deals 13 damage to target creature." (CR 701.8, 120.3, 608.2b): the two targets are
/// judged as the spell resolves, each on its own. A land that is gone or indestructible does not stop the damage, and a creature
/// that is gone takes none.
fn destroy_land_and_deal_13_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    damage_target(g, item, 1, 13);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND, targets::CREATURE], destroy_land_and_deal_13_damage),
    ..oracle::INTO_THE_MAW_OF_HELL
};
