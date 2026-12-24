use cantrip_api::*;
use cantrip_mechanics::history::first_draw_in_own_draw_step;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever an opponent draws a card except the first one they draw in each of their draw steps" (CR 121.1, 603.2): the draw is
/// the trigger, and the exempt first draw is the one `first_draw_in_own_draw_step` names (as Orcish Bowmasters reads it).
fn opponent_draws_past_the_first(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::Drew { player, .. } if *player != q.controller(source) && !first_draw_in_own_draw_step(q, *player) => Fired::PLAIN,
        _ => None,
    }
}

/// The 1/1 green Snake creature token Xyris makes (CR 111.4).
pub static SNAKE_1_1: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Snake)
};

/// "Create a 1/1 green Snake creature token" (CR 111.1).
fn create_a_snake(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SNAKE_1_1, 1)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&SNAKE_1_1];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DREW, opponent_draws_past_the_first),
            create_a_snake,
            "Whenever an opponent draws a card except the first one they draw in each of their draw steps, create a 1/1 green Snake creature token.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
            effects::you_and_that_player_each_draw_that_many,
            "Whenever Xyris deals combat damage to a player, you and that player each draw that many cards.",
        )
        .damage_amount(),
    ],
    ..oracle::XYRIS_THE_WRITHING_STORM
};
