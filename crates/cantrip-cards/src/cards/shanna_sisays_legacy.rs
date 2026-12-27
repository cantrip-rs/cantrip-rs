use cantrip_api::*;
use cantrip_mechanics::{statics, targets};
use cantrip_oracle as oracle;

/// "Shanna can't be the target of abilities your opponents control" (CR 101.2, 602.2b): an ability, not a spell, whose
/// controller is an opponent of Shanna's controller.
fn ability_of_an_opponent(q: &dyn LayerQuery, source: ObjectId, by: &Asker, _: &Chars) -> bool {
    !by.is_spell() && by.controller != q.controller(source)
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(ability_of_an_opponent), applies: targets::is_rule_source }],
    statics: &[static_ability(Layer::PtModify, statics::itself, statics::plus_one_plus_one_per_creature_you_control, "Shanna gets +1/+1 for each creature you control.")],
    ..oracle::SHANNA_SISAYS_LEGACY
};
