use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Creatures you control can't be the targets of blue spells or abilities from blue sources" (CR 101.2, 601.2c, 602.2b): a
/// spell or ability whose source is blue, the colour the card's own text names (CR 612.1), whoever controls it.
fn blue_source(q: &dyn LayerQuery, source: ObjectId, _: &Asker, by_source: &Chars) -> bool {
    by_source.colors.has(q.words(source).color(Color::Blue))
}

/// A creature the controller of Spellbane Centaur controls (CR 109.4).
fn creature_you_control(q: &dyn LayerQuery, source: ObjectId, subject: ObjectId) -> bool {
    q.controller(subject) == q.controller(source) && q.chars(subject).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    targeting_rules: &[TargetingRule { kind: TargetingRuleKind::Forbid(blue_source), applies: creature_you_control }],
    ..oracle::SPELLBANE_CENTAUR
};
