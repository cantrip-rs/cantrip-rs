use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

fn permanent_an_opponent_controls(q: &dyn LayerQuery, source: ObjectId, subject: ObjectId) -> bool {
    q.state().obj(subject).controller != q.state().obj(source).controller
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(loyalty(-3), effects::exile_first_target, "\u{2212}3: Exile target creature.").targets(&[targets::CREATURE])],
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::IgnoreHexproofForYou { players: true }, applies: permanent_an_opponent_controls }],
    ..oracle::KAYA_BANE_OF_THE_DEAD
};
