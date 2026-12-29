use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target artifact, creature, or land. Aftershock deals 3 damage to you." (CR 701.8a, 120.3): the damage is dealt whether or
/// not the target was destroyed. With its one target no longer legal the spell doesn't resolve (CR 608.2b).
fn destroy_and_three_damage_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    g.damage(item.object, Target::Player(item.controller), 3);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ARTIFACT_CREATURE_OR_LAND], destroy_and_three_damage_to_you),
    ..oracle::AFTERSHOCK
};
