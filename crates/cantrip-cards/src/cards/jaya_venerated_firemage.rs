use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, targets};
use cantrip_oracle as oracle;

/// "If another red source you control would deal damage to a permanent or player" (CR 614.1a, 609.7): a red source of any kind, combat
/// damage or not, but not Jaya herself. Damage prevented to nothing is no damage to add to (CR 615.6).
fn another_red_source_you_control_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d)
        if d.amount > 0
            && d.source != asker.source
            && q.controller(d.source) == asker.controller
            && q.chars(d.source).colors.has(q.words(asker.source).color(Color::Red)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        another_red_source_you_control_would_deal_damage,
        replacements::plus::<1>,
        "deals that much damage plus 1 instead",
    )],
    abilities: &[ability(loyalty(-2), effects::damage_first_target::<2>, "\u{2212}2: Jaya deals 2 damage to any target.").targets(&[targets::ANY])],
    ..oracle::JAYA_VENERATED_FIREMAGE
};
