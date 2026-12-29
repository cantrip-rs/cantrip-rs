use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If a source would deal damage to an opponent" (CR 614.1a, 102.3): any source's, whoever controls it, to a player who is your opponent.
fn damage_to_an_opponent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d)
        if d.target.player().is_some_and(|player| q.state().opponents(asker.controller).any(|opponent| opponent == player)))
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_an_opponent,
        replacements::double_that_damage,
        "deals double that damage to that player instead",
    )],
    ..oracle::FIENDISH_DUO
};
