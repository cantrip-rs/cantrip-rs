use cantrip_api::*;
use cantrip_mechanics::{effects, lasting_rules, targets};
use cantrip_oracle as oracle;

/// "Cowards" (CR 109.2, 611.2c), asked as the rule is read: it changes no characteristics, so its set stays open, and one that
/// comes later or becomes a Coward is taken in.
fn cowards(q: &dyn Query, asker: &Asker, _: Target, id: ObjectId) -> bool {
    q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Coward))
}

fn damage_then_cowards_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<3>(g, item)?;
    g.end_sentence();
    lasting_rules::lasting_rule_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_then_cowards_cant_block),
    lasting_rules: &[LastingRule { text: "Cowards can't block this turn.", rule: LastingRuleKind::CantBlock, applies: cowards }],
    ..oracle::PYROPHOBIA
};
