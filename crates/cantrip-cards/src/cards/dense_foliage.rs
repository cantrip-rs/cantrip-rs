use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures can't be the targets of spells." (CR 115.1, 601.2c): a spell can't choose a creature on the battlefield (CR
/// 109.2) as one of its targets. An ability is not a spell, so an ability may still target one (`Asker::is_spell`).
fn spells_cant_target(_: &dyn LayerQuery, _: ObjectId, by: &Asker, _: &Chars) -> bool {
    by.is_spell()
}

/// The creatures the text names: creature permanents on the battlefield (CR 109.2).
fn creature_on_battlefield(q: &dyn LayerQuery, _: ObjectId, subject: ObjectId) -> bool {
    matches!(q.state().obj(subject).zone.kind(), ZoneKind::Battlefield) && q.chars(subject).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(spells_cant_target), applies: creature_on_battlefield }],
    ..oracle::DENSE_FOLIAGE
};
