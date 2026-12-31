use cantrip_api::*;
use cantrip_mechanics::{replacements, targets};
use cantrip_oracle as oracle;

/// "If a red instant or sorcery spell you control or a red planeswalker you control would deal damage to a permanent or player" (CR
/// 614.1a, 120.7): the source is a spell on the stack, or a planeswalker on the battlefield, or as it last was there (CR 608.2h), red
/// as it is. Damage prevented to nothing is no damage (CR 615.6, the ruling).
fn red_spell_or_planeswalker_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    let Proposal::Damage(d) = proposal else { return false };
    let source = q.chars(d.source);
    d.amount > 0
        && replacements::source_you_control_would_deal_damage(q, asker, proposal)
        && source.colors.has(q.words(asker.source).color(Color::Red))
        && match targets::spell_or_last_known(q, d.source) {
            Some(_) => source.is(CardType::Instant) || source.is(CardType::Sorcery),
            None => source.is(CardType::Planeswalker) && q.obj(d.source).zone.is(ZoneKind::Battlefield),
        }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        red_spell_or_planeswalker_would_deal_damage,
        replacements::plus::<2>,
        "deals that much damage plus 2 instead",
    )],
    ..oracle::PYROMANCERS_GAUNTLET
};
