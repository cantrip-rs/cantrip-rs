use cantrip_api::*;
use cantrip_mechanics::targets::{self, filters};
use cantrip_mechanics::{lasting_rules, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature you control assigns combat damage equal to its toughness rather than its power" (CR 510.1a,
/// 611.2a): a rule about the target, which gains no ability, so losing its abilities changes nothing.
fn the_target_assigns_damage_by_toughness_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    Ok(())
}

/// "Create two Food tokens" (CR 111.1, 111.10b): made together, as one event.
fn two_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOOD, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    lasting_rules: &[LastingRule {
        text: "This creature assigns combat damage equal to its toughness rather than its power this turn.",
        rule: LastingRuleKind::AssignsDamageByToughness,
        applies: lasting_rules::the_object_named,
    }],
    abilities: &[
        triggered(THIS_ENTERS, two_foods, "When Bill the Pony enters, create two Food tokens. (They're artifacts with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        ability(
            Cost::sacrifice(1, filters::food),
            the_target_assigns_damage_by_toughness_this_turn,
            "Sacrifice a Food: Until end of turn, target creature you control assigns combat damage equal to its toughness rather than its power.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
    ],
    ..oracle::BILL_THE_PONY
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
