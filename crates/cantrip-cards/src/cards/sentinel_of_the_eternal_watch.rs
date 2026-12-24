use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "At the beginning of combat on each opponent's turn" (CR 507.1, 603.2): the beginning of combat step began on another player's
/// turn, about that player (`StackItem::subject`, "that player"), fixed as it triggers.
fn each_opponents_beginning_of_combat(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::BeginCombat } if q.state().turn.active != me.controller => Fired::about(Target::Player(q.state().turn.active)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::STEP_BEGAN, each_opponents_beginning_of_combat),
            effects::tap_targets,
            "At the beginning of combat on each opponent's turn, tap target creature that player controls.",
        )
        .targets(&[target(targets::creature_that_player_controls)]),
    ],
    ..oracle::SENTINEL_OF_THE_ETERNAL_WATCH
};
