use cantrip_api::*;
use cantrip_mechanics::{combat, overload, pump, targets};
use cantrip_oracle as oracle;

/// "Creatures you don't control" (CR 611.2c), asked as the rule is read: one that arrives later in the turn is one too.
fn creatures_you_dont_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) != asker.controller
}

/// "Target creature you don't control gets -2/-0 until end of turn and attacks this turn if able." Overloaded (CR 702.96a), each
/// creature you don't control: the -2/-0 goes to those there as it resolves, but the requirement to attack (CR 508.1d) changes no
/// characteristic, so it is about whatever creatures you don't control as attackers are declared. CR 611.2c judges the two parts
/// apart; the ruling of 2012-10-01, that later creatures aren't affected, is older than that sentence of the rule, and Teleportal's
/// ruling of 2017-03-14 on the same wording follows it.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = overload::creatures_you_dont_control(g, item);
    instruction(g, |g| {
        for &creature in &creatures {
            pump(g, item.object, creature, -2, 0);
        }
        if item.way == WAY_OVERLOAD {
            g.add_lasting_rule(item, 1, Target::None, Duration::EndOfTurn);
        } else {
            for creature in creatures {
                g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_DONT_CONTROL], effect),
    overload: Some(mana("{3}{U}{R}")),
    lasting_rules: &[
        combat::MUST_ATTACK_THIS_TURN,
        LastingRule {
            text: "Each creature you don't control attacks this turn if able.",
            rule: LastingRuleKind::MustAttack,
            applies: creatures_you_dont_control,
        },
    ],
    ..oracle::CHEMISTERS_TRICK
};
