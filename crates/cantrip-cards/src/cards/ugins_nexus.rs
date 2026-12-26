use cantrip_api::*;
use cantrip_mechanics::{replacements, statics};
use cantrip_oracle as oracle;

/// "If Ugin's Nexus would be put into a graveyard from the battlefield, instead exile it and take an extra turn after this one" (CR 614.1a, 500.7):
/// the player who controlled it takes the turn, as part of the same event.
fn take_an_extra_turn(g: &mut dyn Game, asker: &Asker, _: &[Replaced]) -> Vec<Together> {
    g.add_extra_turns(asker.controller, 1);
    Vec::new()
}

pub static CARD: CardDef = CardDef {
    turn_begin: &[statics::PLAYERS_SKIP_EXTRA_TURNS],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        replacements::this_would_die,
        replacements::exile_instead_apply,
        "exiles it, and its controller takes an extra turn",
    )
    .then(take_an_extra_turn)],
    ..oracle::UGINS_NEXUS
};
