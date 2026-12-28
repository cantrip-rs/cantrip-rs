use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets, triggers};
use cantrip_oracle as oracle;

/// "If another source you control would deal noncombat damage to a permanent or player" (CR 614.1a, 609.7): a source of any
/// kind but Tor Wauki, not combat damage. Damage prevented to nothing is no damage to add to (CR 615.6).
fn another_source_you_control_would_deal_noncombat_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d)
        if d.amount > 0 && !d.combat && d.source != asker.source && q.controller(d.source) == asker.controller)
}

/// Reach and lifelink are core keywords.
pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        another_source_you_control_would_deal_noncombat_damage,
        replacements::plus::<1>,
        "deals that much damage plus 1 instead",
    )],
    abilities: &[triggered(
        triggers::INSTANT_OR_SORCERY_YOU_CAST,
        effects::damage_first_target::<2>,
        "Whenever you cast an instant or sorcery spell, Tor Wauki deals 2 damage to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::TOR_WAUKI_THE_YOUNGER
};
