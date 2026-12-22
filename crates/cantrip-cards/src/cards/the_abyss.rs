use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target nonartifact creature that player controls of their choice" (CR 115.1, 603.3d).
fn upkeep_players_nonartifact_creature(q: &dyn Query, asker: &Asker, target: Target) -> bool {
    (targets::NONARTIFACT_CREATURE.filter)(q, asker, target)
        && target.object().is_some_and(|id| targets::controlled_by_that_player(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::EACH_PLAYERS_UPKEEP, effects::destroy_first_target_no_regen,
        "At the beginning of each player's upkeep, destroy target nonartifact creature that player controls of their choice. It can't be regenerated.")
        .targets(&[target(upkeep_players_nonartifact_creature)])
        .subject_chooses_targets()],
    ..oracle::THE_ABYSS
};
