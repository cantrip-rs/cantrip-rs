use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If another source you control would deal damage to an opponent or a permanent an opponent controls" (CR 614.1a, 609.7): any source of
/// yours but Thor.
fn another_source_of_yours_damages_an_opponent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::damage_you_deal_to_an_opponent_or_their_permanent(q, asker, proposal)
        && matches!(proposal, Proposal::Damage(d) if d.source != asker.source)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        another_source_of_yours_damages_an_opponent,
        replacements::plus::<1>,
        "deals that much damage plus 1 instead",
    )],
    ..oracle::THOR_ASGARDS_AVENGER
};
