use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target blocked creature" (CR 509.1h): it stays blocked when what blocked it has left combat.
fn blocked_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && t.object().is_some_and(|id| q.is_blocked(id))
}

/// "X target blocked creatures assign their combat damage this turn as though they weren't blocked." (CR 510.1b, 609.4): a rule
/// about each creature still a legal target (CR 608.2b), with no choice for its controller.
fn assign_as_though_unblocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    instruction(g, |g| {
        for creature in creatures {
            g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(blocked_creature).counted()], assign_as_though_unblocked),
    lasting_rules: &[LastingRule {
        text: "X target blocked creatures assign their combat damage this turn as though they weren't blocked.",
        rule: LastingRuleKind::AssignsDamageAsThoughUnblocked,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::OUTMANEUVER
};
