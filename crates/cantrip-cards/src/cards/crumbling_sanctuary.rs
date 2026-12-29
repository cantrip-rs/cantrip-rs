use cantrip_api::*;
use cantrip_mechanics::replacements;
use cantrip_oracle as oracle;

/// "If damage would be dealt to a player" (CR 614.1a, 120.3): to any player, by any source.
fn damage_to_a_player(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if d.target.player().is_some())
}

/// "... that player exiles that many cards from the top of their library instead" (CR 614.6): for each player, as many as the damage was;
/// one with fewer cards exiles them all.
fn exiles_that_many(_: &mut dyn Game, _: &Asker, damage: &[Replaced]) -> Vec<Together> {
    damage
        .iter()
        .filter_map(|r| {
            let Proposal::Damage(d) = r.before else { return None };
            Some(Together::ExileFromTop { player: d.target.player()?, count: d.amount })
        })
        .collect()
}

pub static CARD: CardDef = CardDef {
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_a_player,
        replacements::damage_is_not_dealt,
        "exiles that many cards from the top of their library instead",
    )
    .then(exiles_that_many)],
    ..oracle::CRUMBLING_SANCTUARY
};
