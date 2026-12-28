use cantrip_api::*;
use cantrip_mechanics::{destroy_target, effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Devastate deals 1 damage to each creature and each player." The damage follows whether
/// or not the land was destroyed; an indestructible one stays (CR 608.2c, 702.12b).
fn destroy_land_and_damage_everything(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    g.end_sentence();
    effects::damage_each_creature_and_player::<1>(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_land_and_damage_everything),
    ..oracle::DEVASTATE
};
