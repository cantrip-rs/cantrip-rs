use cantrip_api::*;
use cantrip_oracle as oracle;

/// The creature spells `player` has cast this turn (CR 601.2i), with their types as each was cast.
fn creature_spells_cast(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    let history = q.history();
    history.casts_by(player).filter(|cast| cast.chars(q).is(CardType::Creature)).map(|cast| cast.spell).collect()
}

/// The set of the rule (CR 611.2c): the next creature spell its controller casts after the `value` they had cast as it began. A copy
/// isn't cast (CR 707.10), and a cast from any zone counts.
fn the_next_one(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    creature_spells_cast(q, asker.controller).get(q.replacement_value() as usize) == Some(&id)
}

/// "The next creature spell you cast this turn can't be countered. Draw a card." (CR 101.2, 611.2c, 701.6a).
fn insist(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cast_already = creature_spells_cast(g, item.controller).len() as u32;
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
        applies: the_next_one,
    }],
    ..oracle::INSIST
};
