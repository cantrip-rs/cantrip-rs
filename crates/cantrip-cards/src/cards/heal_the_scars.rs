use cantrip_api::*;
use cantrip_mechanics::{effects, regenerate, targets};
use cantrip_oracle as oracle;

/// "Regenerate target creature. You gain life equal to that creature's toughness." (CR 701.19a, 119.3): the toughness read as the
/// spell resolves, after the shield, from the creature the spell still targets.
fn regenerate_target_creature_and_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    regenerate::target(g, item, 0);
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_life_equal_to_toughness_of(g, item.controller, creature)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], regenerate_target_creature_and_gain_its_toughness),
    ..oracle::HEAL_THE_SCARS
};
