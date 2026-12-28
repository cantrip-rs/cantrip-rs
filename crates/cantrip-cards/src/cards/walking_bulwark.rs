use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target creature with defender" (CR 115.1, 702.3).
fn creature_with_defender(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).has(Keyword::Defender))
}

/// "Until end of turn, target creature with defender gains haste, can attack as though it didn't have defender, and assigns
/// combat damage equal to its toughness rather than its power." One instruction: haste is gained (layer 6), the permission to
/// attack (CR 702.3b, 609.4) and the rule of combat damage (CR 510.1a) are no abilities, so the creature keeps them when it
/// loses defender or all its abilities; its power is unchanged (the ruling).
fn march(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::EndOfTurn);
        g.add_effect(item.object, creature, EffectKind::CanAttackDespiteDefender, Duration::EndOfTurn);
        g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    lasting_rules: &[LastingRule {
        text: "This creature assigns combat damage equal to its toughness rather than its power.",
        rule: LastingRuleKind::AssignsDamageByToughness,
        applies: lasting_rules::the_object_named,
    }],
    abilities: &[ability(
        cost("{2}"),
        march,
        "{2}: Until end of turn, target creature with defender gains haste, can attack as though it didn't have defender, and assigns combat damage equal to its toughness rather than its power. Activate only as a sorcery.",
    )
    .sorcery_speed()
    .targets(&[target(creature_with_defender)])],
    ..oracle::WALKING_BULWARK
};
