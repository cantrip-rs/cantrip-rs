use cantrip_api::*;
use cantrip_mechanics::{lasting_rules, monstrosity, triggers};
use cantrip_oracle as oracle;

/// "Creatures without flying your opponents control" (CR 611.2c): judged as blockers are declared, so a creature that comes under
/// an opponent's control later in the turn is taken in, and one that gains flying or leaves the opponents is let go.
fn creatures_without_flying_your_opponents_control(q: &dyn Query, asker: &Asker, about: Target, id: ObjectId) -> bool {
    lasting_rules::creatures_without_flying(q, asker, about, id) && q.controller(id) != asker.controller
}

const MONSTROSITY: &str = "{6}{R}{R}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it becomes monstrous.)";
const TRIGGER: &str = "When this creature becomes monstrous, creatures without flying your opponents control can't block this turn.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{6}{R}{R}"), monstrosity::monstrosity_of_this::<3>, MONSTROSITY),
        triggered(triggers::THIS_BECOMES_MONSTROUS, lasting_rules::lasting_rule_this_turn, TRIGGER),
    ],
    lasting_rules: &[LastingRule {
        text: "Creatures without flying your opponents control can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: creatures_without_flying_your_opponents_control,
    }],
    ..oracle::STONESHOCK_GIANT
};
