use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Cards in graveyards can't be the targets of spells or abilities." (CR 115.1, 601.2c, 602.2b): a card in any graveyard
/// (CR 109.2a), whoever owns it, can't be chosen by a spell or an ability. Nothing else is named: a card in exile or a hand is
/// not in a graveyard.
fn card_in_a_graveyard(q: &dyn LayerQuery, _: ObjectId, subject: ObjectId) -> bool {
    matches!(q.state().obj(subject).zone.kind(), ZoneKind::Graveyard)
}

/// Every spell and every ability is stopped: the text says "spells or abilities", with no limit on whose they are.
fn any_spell_or_ability(_: &dyn LayerQuery, _: ObjectId, _: &Asker, _: &Chars) -> bool {
    true
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this enchantment enters, draw a card.")],
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(any_spell_or_ability), applies: card_in_a_graveyard }],
    ..oracle::GROUND_SEAL
};
