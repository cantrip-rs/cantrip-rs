use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Counter target noncreature spell. Your opponents can't cast noncreature spells this turn." (CR 701.6a, 101.2, 611.2a): one rule about
/// each opponent, whoever cast the spell, made also when it can't be countered (the rulings). With its one target gone the spell
/// doesn't resolve, and no rule is made (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for player in opponents {
            g.add_lasting_rule(item, 0, Target::Player(player), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONCREATURE_SPELL], effect),
    lasting_rules: &[LastingRule {
        text: "Your opponents can't cast noncreature spells this turn.",
        rule: LastingRuleKind::CantBeCast,
        applies: lasting_rules::noncreature_spells,
    }],
    ..oracle::PERMISSION_DENIED
};
