use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, first_draw_reveal, targets, your_turn};
use cantrip_oracle as oracle;

/// "Whenever you reveal a [`kind`] card this way" (CR 603.2): the first card drawn on one of the controller's own turns.
fn revealed_on_your_turn(q: &dyn Query, me: &Asker, event: &Event, kind: fn(&dyn Query, ObjectId) -> bool) -> Option<Fired> {
    your_turn(q, me).then(|| first_draw_reveal::you_reveal_the_first_draw(q, me, event, kind)).flatten()
}

pub static CARD: CardDef = CardDef {
    statics: &[devotion::not_a_creature_below::<{ (1 << Color::Blue as u8) | (1 << Color::Red as u8) }, 7>(
        "As long as your devotion to blue and red is less than seven, Keranos isn't a creature.",
    )],
    // "Reveal the first card you draw on each of your turns." (CR 701.20a)
    play_rules: &[PlayRule::While(your_turn, &[PlayRule::RevealFirstDraw])],
    abilities: &[
        triggered(
            when_asked(EventMask::DREW, |q, me, event| revealed_on_your_turn(q, me, event, |q, card| q.chars(card).is(CardType::Land))),
            effects::draw_a_card,
            "Whenever you reveal a land card this way, draw a card.",
        ),
        triggered(
            when_asked(EventMask::DREW, |q, me, event| revealed_on_your_turn(q, me, event, |q, card| !q.chars(card).is(CardType::Land))),
            effects::damage_first_target::<3>,
            "Whenever you reveal a nonland card this way, Keranos deals 3 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::KERANOS_GOD_OF_STORMS
};
