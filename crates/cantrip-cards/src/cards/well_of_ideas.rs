use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each other player's draw step" (CR 504.1, 603.2): the draw step of a player other than this
/// enchantment's controller, about that player (the subject, "that player"), fixed as it triggers.
fn each_other_players_draw_step(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::Draw } if q.state().turn.active != me.controller => Fired::about(Target::Player(q.state().turn.active)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 2), "When this enchantment enters, draw two cards."),
        triggered(
            when_asked(EventMask::STEP_BEGAN, each_other_players_draw_step),
            effects::that_player_draws_an_additional_card,
            "At the beginning of each other player's draw step, that player draws an additional card.",
        ),
        triggered(triggers::YOUR_DRAW_STEP, |g, item| effects::draw(g, item, 2), "At the beginning of your draw step, draw two additional cards."),
    ],
    ..oracle::WELL_OF_IDEAS
};
