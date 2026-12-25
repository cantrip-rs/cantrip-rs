use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Return target creature an opponent controls to its owner's hand. That creature's owner can't cast spells with the same name as that
/// creature until your next turn" (CR 611.2a, 608.2h): the rule names the owner, not the controller, and carries the creature as it last
/// was on the battlefield. Nothing happens if the target is no longer legal (CR 608.2b).
fn return_it_and_bar_its_name(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(creature).owner;
    g.return_to_hand(&[creature]);
    g.add_lasting_rule_with_value(item, 0, Target::Player(owner), creature.0, Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// "Spells with the same name as that creature" (CR 201.2a): the name the creature the rule carries had on the battlefield - a copy's the
/// copied name, and none for one that was face down, which bars nothing (Reflector Mage's rulings, 2016-01-22).
fn named_as_the_creature(q: &dyn Query, _: &Asker, _: Target, spell: ObjectId) -> bool {
    library::object_names(q, ObjectId(q.replacement_value())).contains(&q.chars(spell).name)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        return_it_and_bar_its_name,
        "When this creature enters, return target creature an opponent controls to its owner's hand. That creature's owner can't cast spells with the same name as that creature until your next turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    lasting_rules: &[LastingRule {
        text: "Until your next turn, that player can't cast spells with the same name as that creature.",
        rule: LastingRuleKind::CantBeCast,
        applies: named_as_the_creature,
    }],
    ..oracle::REFLECTOR_MAGE
};
