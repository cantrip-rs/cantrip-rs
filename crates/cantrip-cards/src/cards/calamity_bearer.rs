use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a Giant source you control would deal damage to a permanent or player" (CR 614.1a, 120.3): a spell or a noncreature permanent too,
/// and one that was a Giant when it left (CR 608.2h). Giant is a word of this card's text (CR 612.2a).
fn a_giant_source_of_yours_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::source_you_control_would_deal_damage(q, asker, proposal)
        && matches!(proposal, Proposal::Damage(d) if q.chars(d.source).has_subtype(q.words(asker.source).subtype(Subtype::Giant)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        a_giant_source_of_yours_would_deal_damage,
        replacements::double_that_damage,
        "deals double that damage instead",
    )],
    ..oracle::CALAMITY_BEARER
};
