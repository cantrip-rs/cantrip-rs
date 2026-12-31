use cantrip_api::*;
use cantrip_mechanics::triggers::noncreature_spell_you_cast;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Whenever Black Bolt becomes the target of a spell or ability an opponent controls" (CR 115.1, 603.2c): the opponent who targeted
/// it is the trigger's subject, so "that player controls" reads their permanents.
fn targeted_by_an_opponent(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameTarget { target: Target::Object(id), controller, .. }
            if *id == me.source && q.state().opponents(me.controller).any(|p| p == *controller) =>
        {
            Fired::about(Target::Player(*controller))
        }
        _ => None,
    }
}

/// "Target nonland permanent that player controls" (CR 115.1, 109.5): a nonland permanent under the control of the trigger's subject
/// (`targets::controlled_by_that_player`), the opponent who targeted Black Bolt.
fn nonland_permanent_that_player_controls(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::controlled_by_that_player(q, id) && !q.chars(id).is(CardType::Land))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast),
            effects::this_gets::<2, 2>,
            "Whenever you cast a noncreature spell, Black Bolt gets +2/+2 until end of turn.",
        ),
        triggered(
            when_asked(EventMask::BECAME_TARGET, targeted_by_an_opponent),
            effects::destroy_first_target,
            "Lethal Voice — Whenever Black Bolt becomes the target of a spell or ability an opponent controls, destroy target nonland permanent that player controls.",
        )
        .targets(&[target(nonland_permanent_that_player_controls)]),
    ],
    ..oracle::BLACK_BOLT_INHUMAN_KING
};
