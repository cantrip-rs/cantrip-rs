use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, target creature defending player controls loses all abilities and has base power and toughness
/// 0/1 until end of turn" (CR 611.2a, 613.1f, 613.4b): the two continuous effects are one instruction, and neither applies if the
/// target is no longer a legal one as this resolves (CR 608.2b). The defending player comes from the attacking creature (CR 508.5).
fn target_loses_all_abilities_and_becomes_0_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::SetPt(0, 1), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS_SUBJECT,
        target_loses_all_abilities_and_becomes_0_1,
        "Whenever this creature attacks, target creature defending player controls loses all abilities and has base power and toughness 0/1 until end of turn.",
    )
    .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS])],
    ..oracle::WARKITE_MARAUDER
};
