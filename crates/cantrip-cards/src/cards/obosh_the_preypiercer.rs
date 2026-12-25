use cantrip_api::*;
use cantrip_mechanics::{choose, replacements};
use cantrip_oracle as oracle;

/// "Your starting deck contains only cards with odd mana values and land cards" (CR 702.139a, 202.3): each card is odd by its mana
/// value, or is a land (a land's mana value is zero, so lands are allowed by type, not by number).
fn only_odd_mana_values_and_lands(q: &dyn Query, deck: &StartingDeck) -> bool {
    deck.cards.iter().all(|&id| choose::mana_value_of_quality(q, id, true) || q.chars(id).is(CardType::Land))
}

/// "If a source you control with an odd mana value would deal damage to a permanent or player" (CR 614.1a, 120.3, 202.3): the damage
/// about to be dealt is by a source the ability's controller controls whose mana value is odd (zero is even, so a token or land is
/// not doubled), as the damage is dealt, to any recipient. Two such effects make it four times as much (CR 614.5).
fn source_you_control_with_odd_mana_value_would_deal_damage(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if q.controller(d.source) == asker.controller && choose::mana_value_of_quality(q, d.source, true))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        source_you_control_with_odd_mana_value_would_deal_damage,
        replacements::double_that_damage,
        "If a source you control with an odd mana value would deal damage to a permanent or player, it deals double that damage to that permanent or player instead.",
    )],
    companion: Some(only_odd_mana_values_and_lands),
    ..oracle::OBOSH_THE_PREYPIERCER
};
