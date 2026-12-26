use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a source would deal 4 or more damage to a permanent or player" (CR 614.1a): each recipient's damage on its own, once it is
/// divided among them.
fn source_would_deal_four_or_more_damage(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.amount >= 4)
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        source_would_deal_four_or_more_damage,
        replacements::it_deals_this_much_damage_instead::<3>,
        "that source deals 3 damage to that permanent or player instead",
    )],
    ..oracle::DIVINE_PRESENCE
};
