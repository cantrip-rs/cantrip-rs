use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{T}: Target creature gains all creature types until end of turn." (CR 611.2a, 613.1d): a layer 4 continuous effect to the
/// cleanup step (CR 514.2) on the target as the ability resolves. With no legal target nothing happens (CR 608.2b).
fn gain_all_creature_types(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| g.add_effect(item.object, creature, EffectKind::AddAllCreatureTypes, Duration::EndOfTurn));
    Ok(())
}

/// "{T}: Target creature loses all creature types until end of turn." (CR 611.2a, 613.1d): the mirror of the ability above, a layer 4
/// continuous effect to the cleanup step (CR 514.2) on the target. A target that is no longer legal is not changed (CR 608.2b).
fn lose_all_creature_types(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| g.add_effect(item.object, creature, EffectKind::LoseAllCreatureTypes, Duration::EndOfTurn));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(TAP, gain_all_creature_types, "{T}: Target creature gains all creature types until end of turn.").targets(&[targets::CREATURE]),
        ability(TAP, lose_all_creature_types, "{T}: Target creature loses all creature types until end of turn.").targets(&[targets::CREATURE]),
    ],
    ..oracle::AMOEBOID_CHANGELING
};
