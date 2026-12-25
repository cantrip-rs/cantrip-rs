use cantrip_api::*;
use cantrip_mechanics::{lands, statics, targets};
use cantrip_oracle as oracle;

/// "Shanna can't be the target of abilities your opponents control" (CR 101.2, 602.2b): an ability, not a spell, whose
/// controller is an opponent of Shanna's controller.
fn ability_of_an_opponent(q: &dyn LayerQuery, source: ObjectId, by: &Asker, _: &Chars) -> bool {
    !by.is_spell() && by.controller != q.controller(source)
}

/// "Shanna gets +1/+1 for each creature you control" (CR 613.4c): "you" is Shanna's controller; Shanna counts itself.
fn plus_one_per_creature_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let n = lands::count_you_control(q, source, &|c| c.is(CardType::Creature));
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(ability_of_an_opponent), applies: targets::is_rule_source }],
    statics: &[static_ability(Layer::PtModify, statics::itself, plus_one_per_creature_you_control, "Shanna gets +1/+1 for each creature you control.")],
    ..oracle::SHANNA_SISAYS_LEGACY
};
