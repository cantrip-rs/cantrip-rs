use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of enchanted player's first upkeep each turn" (CR 503.1a, 603.2): an upkeep step of theirs with none before it this turn
/// (the history holds the steps before the one being matched).
fn enchanted_players_first_upkeep_each_turn(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::enchanted_players_step(q, source, event, Step::Upkeep)
        .filter(|_| !q.history().this_turn().iter().any(|r| matches!(r.event, Event::StepBegan { step: Step::Upkeep, .. })))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PLAYER),
    abilities: &[triggered(
        when(EventMask::STEP_BEGAN, enchanted_players_first_upkeep_each_turn),
        effects::an_additional_upkeep_step,
        "At the beginning of enchanted player's first upkeep each turn, that player gets an additional upkeep step after this step.",
    )],
    ..oracle::PARADOX_HAZE
};
