use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When General Traag enters, you may sacrifice another artifact. When you do, ..." (CR 701.21a, 603.12): the sacrifice is
/// chosen as the ability resolves, and the reflexive ability, with its target, exists only if an artifact was sacrificed.
fn sacrifice_for_damage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::may_sacrifice_when_you_do(g, item, select::another_artifact_permanents(select::up_to(1)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, sacrifice_for_damage, "When General Traag enters, you may sacrifice another artifact. When you do, General Traag deals 4 damage to target creature.")],
    delayed: &[delayed_trigger(effects::damage_first_target::<4>, "When you do, General Traag deals 4 damage to target creature.").targets(&[targets::CREATURE])],
    ..oracle::GENERAL_TRAAG_HEART_OF_STONE
};
