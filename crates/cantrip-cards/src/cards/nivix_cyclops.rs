use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn and can attack this turn as though
/// it didn't have defender." One instruction of two continuous effects from this creature, both of which end in the cleanup step
/// (CR 611.2a, 514.2, 702.3b). Wall of Wonder's ability prints the same pair, with "+4/-4" in place of "+3/+0".
fn gets_3_0_and_can_attack(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::Pump(3, 0), Duration::EndOfTurn);
        g.add_effect(item.object, item.object, EffectKind::CanAttackDespiteDefender, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        gets_3_0_and_can_attack,
        "Whenever you cast an instant or sorcery spell, this creature gets +3/+0 until end of turn and can attack this turn as though it didn't have defender.",
    )],
    ..oracle::NIVIX_CYCLOPS
};
