use cantrip_api::*;
use cantrip_mechanics::{bloodthirst::bloodthirst, combat, targets};
use cantrip_oracle as oracle;

/// "Target creature blocks this creature this turn if able" (CR 509.1c, 611.2a): provoke's requirement, for the turn. With the other
/// ability used on the same creature it is not able to (the ruling).
fn blocks_this_if_able(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::MustBlockAttacker(item.object), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        bloodthirst::<1>(),
        ability(cost("{2}{R}"), combat::target_creature_cant_block_this_creature_this_turn, "{2}{R}: Target creature can't block this creature this turn.").targets(&[targets::CREATURE]),
        ability(cost("{2}{G}"), blocks_this_if_able, "{2}{G}: Target creature blocks this creature this turn if able.").targets(&[targets::CREATURE]),
    ],
    ..oracle::BURNING_TREE_BLOODSCALE
};
