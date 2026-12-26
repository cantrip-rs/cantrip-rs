use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a source you control would deal damage to a permanent or player" (CR 614.1a, 120.3): any source its controller controls,
/// combat or not, to anything, once the damage is divided or assigned among its recipients (the rulings). Damage already
/// prevented to nothing is no damage to triple (CR 615.6).
fn source_you_control_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && q.controller(d.source) == asker.controller)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        source_you_control_would_deal_damage,
        replacements::triple_that_damage,
        "deals triple that damage instead",
    )],
    ..oracle::CITY_ON_FIRE
};
