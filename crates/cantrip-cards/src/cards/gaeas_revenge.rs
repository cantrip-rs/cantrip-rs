use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "This creature can't be the target of nongreen spells or abilities from nongreen sources" (CR 101.2, 601.2c, 602.2b): a
/// spell or ability whose source is not green, the colour the card's own text names (CR 612.1); colorless is nongreen.
fn nongreen_source(q: &dyn LayerQuery, source: ObjectId, _: &Asker, by_source: &Chars) -> bool {
    !by_source.colors.has(q.words(source).color(Color::Green))
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(nongreen_source), applies: targets::is_rule_source }],
    ..oracle::GAEAS_REVENGE
};
