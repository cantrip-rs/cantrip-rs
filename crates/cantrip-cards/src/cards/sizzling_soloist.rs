use cantrip_api::*;
use cantrip_mechanics::{combat, targets, triggers::ANOTHER_CREATURE_YOU_CONTROL_ENTERS};
use cantrip_oracle as oracle;

/// "Alliance \u{2014} Whenever another creature you control enters, target creature an opponent controls can't block this turn. If this is
/// the second time this ability has resolved this turn, that creature attacks during its controller's next combat phase if able" (CR
/// 608.2c, 509.1b, 508.1d, 611.2a). The attack is owed in the next combat phase to begin of whoever controls the creature then, so
/// not in the one this resolves in, and only there. Earlier resolutions this turn are counted in the history, as Venom Connoisseur's
/// alliance counts them.
fn alliance(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let earlier = g.history().resolutions(item);
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
    if earlier == 1 {
        g.end_sentence();
        g.add_lasting_rule(item, 0, Target::Object(creature), Duration::DuringItsControllersNextCombatPhase);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(ANOTHER_CREATURE_YOU_CONTROL_ENTERS, alliance, "Alliance \u{2014} Whenever another creature you control enters, target creature an opponent controls can't block this turn. If this is the second time this ability has resolved this turn, that creature attacks during its controller's next combat phase if able.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    lasting_rules: &[LastingRule { text: "That creature attacks during its controller's next combat phase if able.", ..combat::MUST_ATTACK_THIS_TURN }],
    ..oracle::SIZZLING_SOLOIST
};
