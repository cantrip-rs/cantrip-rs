use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add seven {R}. You can cast only one more spell this turn." A spell, never a mana ability (CR 605.5b). The rule keeps how many
/// spells its controller had cast as it began, this one among them (CR 608.2h).
fn seven_red_then_one_more_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.add_mana(you, Mana::R, 7);
    g.end_sentence();
    let cast = count_u32(g.history().casts_by(you).count());
    g.add_lasting_rule_with_value(item, 0, Target::Player(you), cast, Duration::EndOfTurn);
    Ok(())
}

/// Every spell of the player named once they have cast one since the rule began (CR 101.2): the one being cast is not counted
/// against itself.
fn past_one_more(q: &dyn Query, _: &Asker, about: Target, spell: ObjectId) -> bool {
    about.player().is_some_and(|you| q.history().casts_by(you).filter(|c| c.spell != spell).count() > q.replacement_value() as usize)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], seven_red_then_one_more_spell),
    lasting_rules: &[LastingRule { text: "You can cast only one more spell this turn.", rule: LastingRuleKind::CantBeCast, applies: past_one_more }],
    ..oracle::IRENCRAG_FEAT
};
