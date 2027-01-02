use cantrip_api::*;
use cantrip_mechanics::lasting_rules;
use cantrip_oracle as oracle;

/// "The next creature spell you cast this turn can't be countered. Draw a card." (CR 101.2, 611.2c, 701.6a).
fn insist(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cast_already = lasting_rules::creature_spells_cast_this_turn(g, item.controller).len() as u32;
    g.add_lasting_rule_with_value(item, 0, Target::None, cast_already, Duration::EndOfTurn);
    g.end_sentence();
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], insist),
    lasting_rules: &[LastingRule {
        text: "The next creature spell you cast this turn can't be countered.",
        rule: LastingRuleKind::CantBeCountered,
        applies: lasting_rules::the_next_creature_spell_you_cast,
    }],
    ..oracle::INSIST
};
