use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target land. Star of Extinction deals 20 damage to each creature and each planeswalker." (CR 701.8, 120.3,
/// 608.2b): with the land no longer a legal target the spell does nothing; an indestructible land stays and the damage is
/// dealt all the same.
fn star(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    effects::damage_each_creature_and_planeswalker(g, item, 20);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::LAND], star), ..oracle::STAR_OF_EXTINCTION };
