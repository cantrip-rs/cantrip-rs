use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules};
use cantrip_oracle as oracle;

/// "Creatures your opponents control", read as blockers are declared (CR 611.2c, the ruling).
fn creatures_your_opponents_control(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.state().opponents(asker.controller).any(|p| p == q.controller(id))
}

/// "Hazardous Blast deals 1 damage to each creature your opponents control." (CR 120.3) "Creatures your opponents control
/// can't block this turn." (CR 509.1b, 611.2c): a rule of the game, so creatures that come or become creatures later, and
/// ones the damage did not reach, are under it (the ruling).
fn blast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_opponents_control(g, item, 1);
    g.end_sentence();
    lasting_rules::lasting_rule_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], blast),
    lasting_rules: &[LastingRule {
        text: "Creatures your opponents control can't block this turn.",
        rule: LastingRuleKind::CantBlock,
        applies: creatures_your_opponents_control,
    }],
    ..oracle::HAZARDOUS_BLAST
};
