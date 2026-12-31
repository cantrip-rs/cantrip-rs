use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets, tokens, top_of_library, triggers};
use cantrip_oracle as oracle;

/// "Each player exiles the top card of their library. Until your next end step, each player may play the card they exiled this way."
/// (CR 101.4, 305.1, 406, 500.4): the cards leave together, and each that reached exile may be played by the player whose library
/// it was, a land as a land play, until the next end step of this ability's controller, whoever's turns come between.
fn each_player_exiles_and_may_play(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let tops: Vec<ObjectId> = players.iter().flat_map(|&p| top_of_library(g, p, 1)).collect();
    let grant = PlayGrant { lands: true, expiry: Expiry::UntilNextEndStepOf(item.controller), ..PlayGrant::CAST };
    for card in g.exile_all(&tops) {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, g.obj(card).owner, grant);
        }
    }
    Ok(())
}

/// "Whenever a player plays a land from exile or casts a spell from exile" (CR 305.1, 601.2a, 603.2): any player.
fn a_player_plays_a_land_or_casts_a_spell_from_exile(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    let from_exile = matches!(*event, Event::LandPlayed { land, .. } if history::land_played_from(q, land).is_some_and(|from| from.is(ZoneKind::Exile)))
        || matches!(*event, Event::SpellCast { spell, .. } if q.obj(spell).cast_from == Some(ZoneKind::Exile));
    if from_exile { Fired::PLAIN } else { None }
}

/// "You put a +1/+1 counter on target creature and create a Food token."
fn counter_and_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::plus_one_counter_on_target(g, item)?;
    tokens::create_a_food_token(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            each_player_exiles_and_may_play,
            "At the beginning of your end step, each player exiles the top card of their library. Until your next end step, each player may play the card they exiled this way.",
        ),
        triggered(
            when(EventMask(EventMask::SPELL_CAST.0 | EventMask::LAND_PLAYED.0), a_player_plays_a_land_or_casts_a_spell_from_exile),
            counter_and_food,
            "Whenever a player plays a land from exile or casts a spell from exile, you put a +1/+1 counter on target creature and create a Food token.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::ROCCO_STREET_CHEF
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
