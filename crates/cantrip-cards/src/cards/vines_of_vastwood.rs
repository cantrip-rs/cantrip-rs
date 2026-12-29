use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Target creature can't be the target of spells or abilities your opponents control this turn. If this spell was kicked, that
/// creature gets +4/+4 until end of turn." The first sentence is a rule about that creature for the opponents of this spell's
/// controller, whoever controls the creature (the ruling), and no hexproof (CR 702.11b).
fn vines(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    g.end_sentence();
    if item.kicked > 0 {
        effects::target_creature_gets::<4, 4>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{G}")),
    spell: spell(&[targets::CREATURE], vines),
    lasting_rules: &[LastingRule {
        text: "Target creature can't be the target of spells or abilities your opponents control this turn.",
        rule: LastingRuleKind::CantBeTargetedByOpponents,
        applies: lasting_rules::the_object_named,
    }],
    ..oracle::VINES_OF_VASTWOOD
};
