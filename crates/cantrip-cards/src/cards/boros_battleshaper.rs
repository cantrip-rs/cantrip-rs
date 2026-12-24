use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets, triggers};
use cantrip_oracle as oracle;

/// Each target may be left out, one creature may be both (each "target" is chosen on its own, CR 115.3), and one that is no
/// longer legal gets nothing (CR 608.2b). "Attacks or blocks this combat if able" is two requirements, each of the declaration it
/// concerns (CR 508.1d, 509.1c), and "can't attack or block" two restrictions, which win over them (CR 508.1c, 509.1b). All are
/// effects on the creature and no ability of it, until this combat ends (CR 611.2a).
fn one_must_and_one_cant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        if let Some(creature) = targets::object(g, item, 0) {
            g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfCombat);
            g.add_effect(item.object, creature, EffectKind::MustBlock, Duration::EndOfCombat);
        }
        if let Some(creature) = targets::object(g, item, 1) {
            g.add_effect(item.object, creature, EffectKind::CantAttack, Duration::EndOfCombat);
            g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfCombat);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_BEGINNING_OF_COMBAT,
        one_must_and_one_cant,
        "At the beginning of each combat, up to one target creature attacks or blocks this combat if able and up to one target creature can't attack or block this combat.",
    )
    .targets(&[up_to_one(targets::CREATURE.filter), up_to_one(targets::CREATURE.filter)])],
    lasting_rules: &[LastingRule {
        text: "That creature attacks this combat if able.",
        rule: LastingRuleKind::MustAttack,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::BOROS_BATTLESHAPER
};
