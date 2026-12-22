use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets, triggers};
use cantrip_oracle as oracle;

/// "Constellation — Whenever this creature or another enchantment you control enters, target creature must be blocked this turn if
/// able." The requirement is a rule of the game on that one creature for the turn (CR 509.1c, 611.2c), not a characteristic; it
/// names the creature as the ability resolves, and nothing happens if the target is no longer legal (CR 608.2b).
fn target_creature_must_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
        target_creature_must_be_blocked_this_turn,
        "Constellation — Whenever this creature or another enchantment you control enters, target creature must be blocked this turn if able.",
    )
    .targets(&[targets::CREATURE])],
    lasting_rules: &[LastingRule {
        text: "It must be blocked this turn if able.",
        rule: LastingRuleKind::MustBeBlocked,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::GOLDENHIDE_OX
};
