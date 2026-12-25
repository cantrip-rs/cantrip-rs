use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "This creature can't be the target of black or red spells your opponents control" (CR 101.2, 601.2c): a spell an opponent of
/// its controller controls that is black or red, the colours the card's own text names (CR 612.1).
fn black_or_red_spell_of_an_opponent(q: &dyn LayerQuery, source: ObjectId, by: &Asker, by_source: &Chars) -> bool {
    by.is_spell()
        && by.controller != q.controller(source)
        && (by_source.colors.has(q.words(source).color(Color::Black)) || by_source.colors.has(q.words(source).color(Color::Red)))
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(black_or_red_spell_of_an_opponent), applies: targets::is_rule_source }],
    ..oracle::FIENDSLAYER_PALADIN
};
