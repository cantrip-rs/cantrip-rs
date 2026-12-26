use cantrip_api::*;
use cantrip_mechanics::replacements::{damage_you_deal_to_an_opponent_or_their_permanent, plus};
use cantrip_oracle as oracle;

/// "If a red or artifact source you control would deal damage to an opponent or a permanent an opponent controls" (CR 614.1,
/// 120.3): damage a source you control would deal to an opponent or their permanent, from a source that is red or an artifact.
/// The colour word is read through the card's own words (CR 612), and the colour is asked of the damage source
/// (`damage_source_chars`, CR 609.7b), so a colorless source is never red for this.
fn red_or_artifact_source_you_control_damages_an_opponent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    damage_you_deal_to_an_opponent_or_their_permanent(q, asker, proposal)
        && matches!(proposal, Proposal::Damage(d) if {
            let chars = q.damage_source_chars(d.source);
            chars.colors.has(q.words(asker.source).color(Color::Red)) || chars.is(CardType::Artifact)
        })
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        red_or_artifact_source_you_control_damages_an_opponent,
        plus::<1>,
        "If a red or artifact source you control would deal damage to an opponent or a permanent an opponent controls, it deals that much damage plus 1 instead.",
    )],
    ..oracle::MECHANIZED_WARFARE
};
