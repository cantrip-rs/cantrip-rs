use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target spell can't be countered" (CR 611.2c): the rule is about the one spell the ability named, so it is kept for that
/// object and no other. It ends with the turn, which no spell stays on the stack past. Nothing if the target is no longer a spell (CR 608.2b).
fn target_spell_cant_be_countered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(spell), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{R/G}"),
        target_spell_cant_be_countered,
        "{R/G}: Target spell can't be countered.",
    )
    .targets(&[targets::SPELL])],
    lasting_rules: &[LastingRule {
        text: "This spell can't be countered.",
        rule: LastingRuleKind::CantBeCountered,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::VEXING_SHUSHER
};
