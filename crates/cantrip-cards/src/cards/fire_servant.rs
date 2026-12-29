use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a red instant or sorcery spell you control would deal damage" (CR 112.1, 614.1a, 609.7): the spell itself is the source, still on the
/// stack as it resolves, red there ("red" read through this card's words, CR 612.2). An ability, or an object the spell tells to deal
/// the damage (the ruling), is not the spell.
fn a_red_instant_or_sorcery_spell_you_control(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    if !replacements::a_spell_would_deal_damage(q, asker, proposal) || !replacements::source_you_control_would_deal_damage(q, asker, proposal) {
        return false;
    }
    let Proposal::Damage(d) = proposal else { return false };
    let spell = q.damage_source_chars(d.source);
    (spell.is(CardType::Instant) || spell.is(CardType::Sorcery)) && spell.colors.has(q.words(asker.source).color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        a_red_instant_or_sorcery_spell_you_control,
        replacements::double_that_damage,
        "deals double that damage instead",
    )],
    ..oracle::FIRE_SERVANT
};
