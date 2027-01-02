use cantrip_api::*;
use cantrip_mechanics::{destroy_target, sacrifice_one_of, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. If that land was legendary, its controller sacrifices another land of their choice." (CR 608.2h, 701.21a):
/// whether it was legendary and who controlled it are read from its last known state once it is destroyed. "Another": a legendary land
/// that was not destroyed (indestructible) can't be the one sacrificed.
fn destroy_and_sacrifice_another_if_legendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(land) = destroy_target(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    if g.chars(land).supertypes.legendary {
        let player = g.controller(land);
        let mut others = g.permanents_of(player);
        others.retain(|&id| id != land && g.chars(id).is(CardType::Land));
        sacrifice_one_of(g, player, item.object, 1, others)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::LAND], destroy_and_sacrifice_another_if_legendary),
    ..oracle::FEAST_OF_WORMS
};
