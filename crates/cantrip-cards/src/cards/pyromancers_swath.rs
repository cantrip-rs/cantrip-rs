use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

/// "If an instant or sorcery source you control would deal damage to a permanent or player" (CR 614.1a, 609.7): a spell, or an instant
/// or sorcery card whose ability deals the damage. Damage prevented to nothing is no damage (CR 615.6, the ruling).
fn instant_or_sorcery_source_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::source_you_control_would_deal_damage(q, asker, proposal)
        && matches!(proposal, Proposal::Damage(d) if d.amount > 0
            && [CardType::Instant, CardType::Sorcery].iter().any(|&kind| q.chars(d.source).is(kind)))
}

fn discard_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.discard_hand(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        instant_or_sorcery_source_would_deal_damage,
        replacements::plus::<2>,
        "deals that much damage plus 2 instead",
    )],
    abilities: &[triggered(triggers::EACH_END_STEP, discard_your_hand, "At the beginning of each end step, discard your hand.")],
    ..oracle::PYROMANCERS_SWATH
};
