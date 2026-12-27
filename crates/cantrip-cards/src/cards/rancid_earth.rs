use cantrip_api::*;
use cantrip_mechanics::{effects, targets, threshold};
use cantrip_oracle as oracle;

/// "Destroy target land. Threshold — If there are seven or more cards in your graveyard, instead destroy that land and Rancid Earth
/// deals 1 damage to each creature and each player." (CR 701.8, 120.3, 608.2c): the threshold is read as the spell resolves, before
/// the land is destroyed (the land then goes to a graveyard). The spell has one target, so if the land is gone nothing happens.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let instead = threshold(g, item.controller);
    cantrip_mechanics::destroy_target(g, item, 0);
    if instead {
        effects::damage_each_creature_and_player::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::LAND], effect), ..oracle::RANCID_EARTH };
