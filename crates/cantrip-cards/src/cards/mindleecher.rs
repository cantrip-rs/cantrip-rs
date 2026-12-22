use cantrip_api::*;
use cantrip_mechanics::{library, mutate};
use cantrip_oracle as oracle;

/// "Whenever this creature mutates, exile the top card of each opponent's library face down. You may look at and play those
/// cards for as long as they remain exiled" (CR 702.140d, 406.3, 406.3a, 601.3): the cards leave
/// together, whoever's they are, and only this creature's controller may look at them, cast them or play a land among them.
fn exile_top_of_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let tops: Vec<ObjectId> = opponents.into_iter().flat_map(|opponent| cantrip_mechanics::top_of_library(g, opponent, 1)).collect();
    library::exile_face_down_may_look_and_play(g, &tops, item.controller, PlayGrant { lands: true, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    ways: &[mutate::way(mana("{4}{B}"), "Mutate {4}{B}")],
    abilities: &[triggered(mutate::THIS_MUTATES, exile_top_of_each_opponent, "Whenever this creature mutates, exile the top card of each opponent's library face down. You may look at and play those cards for as long as they remain exiled.")],
    ..oracle::MINDLEECHER
};
