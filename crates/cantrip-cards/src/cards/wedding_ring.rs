use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent creates a token that's a copy of it" (CR 707.2, 111.2): as it last was if it has left the battlefield (CR 608.2h).
/// The token was not cast, so it makes no other.
fn target_opponent_creates_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = targets::player(g, item, 0) {
        g.create_token_copies(item.object, opponent, 1)?;
    }
    Ok(())
}

/// "An opponent who controls an artifact named Wedding Ring ... during their turn" (CR 201.2): judged as the event happens.
fn an_opponent_with_a_ring_on_their_turn(q: &dyn Query, me: &Asker, player: PlayerId) -> bool {
    q.state().turn.active == player
        && q.state().opponents(me.controller).any(|p| p == player)
        && q.permanents_of(player)
            .into_iter()
            .any(|id| q.chars(id).is(CardType::Artifact) && library::object_names(q, id).contains(&oracle::WEDDING_RING.name))
}

fn such_an_opponent_draws(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Drew { player, .. } = event else { return None };
    if an_opponent_with_a_ring_on_their_turn(q, me, *player) { Fired::PLAIN } else { None }
}

/// The life gained is the trigger's data, for "that much life".
fn such_an_opponent_gains_life(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::LifeChange { player, delta, .. } = event else { return None };
    if *delta > 0 && an_opponent_with_a_ring_on_their_turn(q, me, *player) {
        Some(Fired { subject: Target::None, data: [*delta as u32, 0] })
    } else {
        None
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_IF_IT_WAS_CAST,
            target_opponent_creates_a_copy,
            "When this artifact enters, if it was cast, target opponent creates a token that's a copy of it.",
        )
        .targets(&[targets::OPPONENT]),
        triggered(
            when_asked(EventMask::DREW, such_an_opponent_draws),
            effects::draw_a_card,
            "Whenever an opponent who controls an artifact named Wedding Ring draws a card during their turn, you draw a card.",
        ),
        triggered(
            when_asked(EventMask::LIFE_CHANGE, such_an_opponent_gains_life),
            effects::gain_that_much_life,
            "Whenever an opponent who controls an artifact named Wedding Ring gains life during their turn, you gain that much life.",
        ),
    ],
    ..oracle::WEDDING_RING
};
