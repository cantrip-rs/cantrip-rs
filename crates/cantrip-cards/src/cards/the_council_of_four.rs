use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens};
use cantrip_oracle as oracle;

/// "Whenever a player draws their second card during their turn" (CR 121.1, 603.2): the second card a player has drawn this
/// turn, the draw step's counted, only while that player is the active one; any player, this one's controller included.
fn a_player_draws_their_second_card_in_their_turn(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    let player = history::second_card_drawn_this_turn(q, event)?;
    (player == q.state().turn.active).then_some(()).and(Fired::PLAIN)
}

/// "Whenever a player casts their second spell during their turn" (CR 601.2i, 603.2): counted from the turn's start, so the
/// first one cast before this arrived, or countered since, counts.
fn a_player_casts_their_second_spell_in_their_turn(q: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    match event {
        Event::SpellCast { player, nth: 2, .. } if *player == q.state().turn.active => Fired::PLAIN,
        _ => None,
    }
}

/// "You create a 2/2 white Knight creature token."
fn a_knight(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KNIGHT_2_2_WHITE, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DREW, a_player_draws_their_second_card_in_their_turn),
            |g, item| effects::draw(g, item, 1),
            "Whenever a player draws their second card during their turn, you draw a card.",
        ),
        triggered(
            when(EventMask::SPELL_CAST, a_player_casts_their_second_spell_in_their_turn),
            a_knight,
            "Whenever a player casts their second spell during their turn, you create a 2/2 white Knight creature token.",
        ),
    ],
    ..oracle::THE_COUNCIL_OF_FOUR
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT_2_2_WHITE];
