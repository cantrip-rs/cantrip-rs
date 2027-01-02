use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a source would deal damage to this creature" (CR 614.1a): damage already prevented to nothing is no damage (CR 615.6).
fn damage_to_this(_: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount > 0 && d.target == Target::Object(asker.source))
}

pub static CARD: CardDef = CardDef {
    replacements: &[
        replacement(ReplacementKind::Damage, replacements::damage_to_you, replacements::double_that_damage, "deals double that damage to you instead"),
        replacement(ReplacementKind::Damage, damage_to_this, replacements::double_that_damage, "deals double that damage to this creature instead"),
    ],
    ..oracle::GOLDNIGHT_CASTIGATOR
};
