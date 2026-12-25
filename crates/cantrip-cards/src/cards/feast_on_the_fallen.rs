use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If an opponent lost life last turn" (CR 603.4): in the turn before this one, whoever took it, also an opponent who has since
/// left the game.
fn an_opponent_lost_life_last_turn(q: &dyn Query, asker: &Asker) -> bool {
    let last_turn = q.state().turn.number.saturating_sub(1);
    q.history().all().iter().any(|record| {
        record.turn == last_turn
            && matches!(record.event, Event::LifeChange { player, delta, .. } if delta < 0 && q.state().opponents_ever(asker.controller).any(|p| p == player))
    })
}

/// "At the beginning of each upkeep, if an opponent lost life last turn, put a +1/+1 counter on target creature you control."
/// (CR 503.1a, 603.2, 603.4): it triggers on every upkeep, and the intervening "if" is checked again as it resolves.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::EACH_UPKEEP, effects::plus_one_counter_on_target, "At the beginning of each upkeep, if an opponent lost life last turn, put a +1/+1 counter on target creature you control.")
        .condition(an_opponent_lost_life_last_turn)
        .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::FEAST_ON_THE_FALLEN
};
