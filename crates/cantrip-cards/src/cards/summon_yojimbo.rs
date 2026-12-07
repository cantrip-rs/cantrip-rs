use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// I: "target artifact, enchantment, or tapped creature an opponent controls" (CR 115.1, 608.2b): a permanent another player
/// controls that is an artifact or an enchantment, tapped or not, or a creature that is tapped - when chosen and again as the
/// chapter resolves.
fn artifact_enchantment_or_tapped_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && q.controller(id) != asker.controller && {
        let c = q.chars(id);
        c.is(CardType::Artifact) || c.is(CardType::Enchantment) || (c.is(CardType::Creature) && q.obj(id).tapped)
    })
}

/// II, III: "Until your next turn, creatures can't attack you unless their controller pays {2} for each of those creatures"
/// (CR 508.1d, 508.1h, 611.2c): a rule of the game about every creature, read as attackers are declared, protecting the
/// player who controlled the chapter as it resolved, whatever becomes of this Saga, until that player's next turn begins
/// (CR 611.2a). Each chapter makes its own effect, so with both in force the cost is {4} a creature.
fn creatures_cant_attack_you_unless_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.add_lasting_rule(item, 0, Target::Player(you), Duration::UntilNextTurnOf(you));
    Ok(())
}

/// "Creatures": every creature, whoever controls it, as the rule is read (CR 611.2c).
fn every_creature(q: &dyn Query, _: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature)
}

/// IV: "Create X Treasure tokens, where X is the number of opponents who control a creature with power 4 or greater"
/// (CR 111.1, 608.2h): X is counted once, as the chapter resolves, through the layers; an opponent counts once however many
/// such creatures they control. The Treasures are created together.
fn create_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let x = opponents
        .into_iter()
        .filter(|&opponent| {
            g.state().battlefield().iter().any(|&id| {
                let c = g.chars(id);
                g.controller(id) == opponent && c.is(CardType::Creature) && c.power.is_some_and(|p| p >= 4)
            })
        })
        .count();
    tokens::create(g, you, &tokens::TREASURE, x as u32)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::exile_first_target, "I \u{2014} Exile target artifact, enchantment, or tapped creature an opponent controls.")
            .targets(&[target(artifact_enchantment_or_tapped_creature_an_opponent_controls)]),
        chapter(2, creatures_cant_attack_you_unless_paid, "II, III \u{2014} Until your next turn, creatures can't attack you unless their controller pays {2} for each of those creatures."),
        chapter(3, creatures_cant_attack_you_unless_paid, "II, III \u{2014} Until your next turn, creatures can't attack you unless their controller pays {2} for each of those creatures."),
        chapter(4, create_treasures, "IV \u{2014} Create X Treasure tokens, where X is the number of opponents who control a creature with power 4 or greater."),
    ],
    lasting_rules: &[LastingRule {
        text: "Until your next turn, creatures can't attack you unless their controller pays {2} for each of those creatures.",
        rule: LastingRuleKind::AttackingYouCosts(mana("{2}")),
        applies: every_creature,
    }],
    ..oracle::SUMMON_YOJIMBO
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
