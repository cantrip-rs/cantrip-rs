use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, triggers};
use cantrip_oracle as oracle;

/// "Creatures you control ... can't be blocked by creature tokens this turn" (CR 611.2c): it changes no characteristics, so its set is asked
/// as the rule is read, and a creature that comes under your control later is taken in, while one that leaves it is let go.
fn creatures_you_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller
}

/// "Creatures you control gain first strike and trample until end of turn and can't be blocked by creature tokens this turn" (CR 611.2a,
/// 611.2c): the creatures you control as the ability resolves gain the keywords; which creatures the other part is about is
/// determined independently. One instruction, so the state triggers judge the two together.
fn first_strike_trample_and_no_token_blockers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike, Keyword::Trample]).0 }>(g, item)?;
        lasting_rules::lasting_rule_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        first_strike_trample_and_no_token_blockers,
        "Whenever this creature and at least two other creatures attack, creatures you control gain first strike and trample until end of turn and can't be blocked by creature tokens this turn.",
    )],
    lasting_rules: &[LastingRule {
        text: "Creatures you control can't be blocked by creature tokens this turn.",
        rule: LastingRuleKind::CantBeBlockedByTokens,
        applies: creatures_you_control,
    }],
    ..oracle::LEGION_LOYALIST
};
