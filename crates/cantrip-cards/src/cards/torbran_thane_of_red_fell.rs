use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a red source you control would deal damage to an opponent or a permanent an opponent controls" (CR 614.1a, 609.7c): "red" read
/// through this card's words (CR 612.2), of the source as a source of damage.
fn a_red_source_of_yours_damages_an_opponent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    replacements::damage_you_deal_to_an_opponent_or_their_permanent(q, asker, proposal)
        && matches!(proposal, Proposal::Damage(d) if q.damage_source_chars(d.source).colors.has(q.words(asker.source).color(Color::Red)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        a_red_source_of_yours_damages_an_opponent,
        replacements::plus::<2>,
        "deals that much damage plus 2 instead",
    )],
    ..oracle::TORBRAN_THANE_OF_RED_FELL
};
