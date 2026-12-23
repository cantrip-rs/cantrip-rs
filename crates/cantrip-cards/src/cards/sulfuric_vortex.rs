use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::EACH_PLAYERS_UPKEEP};
use cantrip_oracle as oracle;

/// "If a player would gain life" (CR 614.1a, 119.10): any player's gain, whatever causes it. It is a replacement and not "players
/// can't gain life" (CR 119.7), so an exchange of life totals is still made and only its gain is lost.
fn a_player_would_gain_life(_: &dyn Query, _: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::LifeChange(l) if l.amount > 0)
}

/// "That player gains no life instead."
fn that_player_gains_no_life(_: &dyn Query, _: &Asker, proposal: &mut Proposal) {
    if let Proposal::LifeChange(l) = proposal {
        l.amount = 0;
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        EACH_PLAYERS_UPKEEP,
        |g, item| effects::damage_that_player(g, item, 2),
        "At the beginning of each player's upkeep, this enchantment deals 2 damage to that player.",
    )],
    replacements: &[replacement(ReplacementKind::LifeChange, a_player_would_gain_life, that_player_gains_no_life, "that player gains no life")],
    ..oracle::SULFURIC_VORTEX
};
