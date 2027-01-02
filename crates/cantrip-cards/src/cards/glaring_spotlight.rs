use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "Creatures your opponents control with hexproof" (CR 702.11e, 609.4): the creatures of the rule, asked as each target is chosen.
/// Only a hexproof one is ever judged by it.
fn creature_an_opponent_controls(q: &dyn LayerQuery, source: ObjectId, subject: ObjectId) -> bool {
    q.chars(subject).is(CardType::Creature) && q.state().obj(subject).controller != q.state().obj(source).controller
}

/// "Creatures you control gain hexproof until end of turn and can't be blocked this turn." Hexproof goes to the creatures there
/// as it resolves (CR 611.2c); "can't be blocked" changes no characteristic, so it takes in creatures that come under their
/// control later (the ruling).
fn hexproof_and_unblockable(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        effects::creatures_you_control_gain(g, item, &[Keyword::Hexproof]);
        g.add_lasting_rule(item, 0, Target::None, Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{3}").and(SACRIFICE_THIS),
        hexproof_and_unblockable,
        "{3}, Sacrifice this artifact: Creatures you control gain hexproof until end of turn and can't be blocked this turn.",
    )],
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::IgnoreHexproofForYou { players: false }, applies: creature_an_opponent_controls }],
    lasting_rules: &[LastingRule {
        text: "Creatures you control can't be blocked this turn.",
        rule: LastingRuleKind::CantBeBlocked,
        applies: lasting_rules::creatures_you_control,
    }],
    ..oracle::GLARING_SPOTLIGHT
};
