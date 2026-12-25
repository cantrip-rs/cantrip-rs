use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "If you lost life last turn" (CR 119.3, 500.1, 603.4): any loss of life of yours, by damage, payment or effect, during the turn just
/// before this one, whoever's turn it was and whatever life you gained beside it.
fn you_lost_life_last_turn(q: &dyn Query, asker: &Asker) -> bool {
    let last_turn = q.state().turn.number.saturating_sub(1);
    q.history()
        .all()
        .iter()
        .any(|r| r.turn == last_turn && matches!(r.event, Event::LifeChange { player, delta, .. } if player == asker.controller && delta < 0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        tokens::create_a_soldier,
        "At the beginning of each upkeep, if you lost life last turn, create a 1/1 white Soldier creature token.",
    )
    .condition(you_lost_life_last_turn)],
    ..oracle::FIRST_RESPONSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
