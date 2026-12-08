use cantrip_api::*;
use cantrip_oracle as oracle;

/// "If a source you control would deal damage to a permanent or player" (CR 614.1a, 120.3): any source its controller controls,
/// combat or not, to anything, once the damage is divided or assigned among its recipients (the rulings). Damage already
/// prevented to nothing is no damage to triple (CR 615.6).
fn source_you_control_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && q.controller(d.source) == asker.controller)
}

/// "... it deals triple that damage instead." Each City on Fire applies once (CR 614.5), so two make nine times the damage.
fn triple_that_damage(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::Damage(d) = proposal {
        d.amount = d.amount * 3;
    }
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        source_you_control_would_deal_damage,
        triple_that_damage,
        "deals triple that damage instead",
    )],
    ..oracle::CITY_ON_FIRE
};
