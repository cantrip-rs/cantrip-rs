use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "This creature can't be the target of blue or black spells" (CR 101.2, 601.2c): a spell, not an ability, that is blue or black,
/// the colours the card's own text names (CR 612.1).
fn blue_or_black_spell(q: &dyn LayerQuery, source: ObjectId, by: &Asker, by_source: &Chars) -> bool {
    by.is_spell() && (by_source.colors.has(q.words(source).color(Color::Blue)) || by_source.colors.has(q.words(source).color(Color::Black)))
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(blue_or_black_spell), applies: targets::is_rule_source }],
    ..oracle::KARPLUSAN_STRIDER
};
