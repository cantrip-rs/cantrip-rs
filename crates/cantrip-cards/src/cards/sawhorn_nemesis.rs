use cantrip_api::*;
use cantrip_mechanics::{choose, replacements};
use cantrip_oracle as oracle;

/// "As this creature enters, choose a player" (CR 614.12a).
fn choose_a_player(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::a_player_as_enters(g, entering, "Double damage")
}

/// "If a source would deal damage to the chosen player or a permanent they control" (CR 614.1a, 607.2d): the player this creature's own
/// ability had chosen.
fn damage_to_the_chosen_player_or_their_permanent(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::Damage(d) if q.state().chosen_player(q.linked_to(asker)).is_some_and(|chosen| {
        d.target.player() == Some(chosen) || d.target.object().is_some_and(|permanent| q.controller(permanent) == chosen)
    }))
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_player),
    replacements: &[replacement(
        ReplacementKind::Damage,
        damage_to_the_chosen_player_or_their_permanent,
        replacements::double_that_damage,
        "deals double that damage instead",
    )],
    ..oracle::SAWHORN_NEMESIS
};
