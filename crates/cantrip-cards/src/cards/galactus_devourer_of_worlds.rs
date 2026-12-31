use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Galactus attacks an opponent with the most life among your opponents each combat if able unless you control a creature named
/// Silver Surfer, Galactus's Herald" (CR 508.1d): asked as attackers are declared of each player he could attack, so any opponent
/// tied for the most is enough, and his controller's own life total doesn't count. The Herald is known by the name it has (CR
/// 201.2a), a copy of it too and a face-down one not, and must be a creature then.
fn galactus_attacks_an_opponent_with_the_most_life(q: &dyn Query, me: &Asker, creature: ObjectId, player: PlayerId) -> bool {
    let state = q.state();
    let life = |p: PlayerId| state.player(p).life;
    let herald = |id| q.chars(id).is(CardType::Creature) && library::object_names(q, id).contains(&"Silver Surfer, Galactus's Herald");
    creature == me.source
        && state.opponents(me.controller).any(|p| p == player)
        && state.opponents(me.controller).all(|p| life(p) <= life(player))
        && !q.permanents_of(me.controller).into_iter().any(herald)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ENTERS, effects::exile_first_target, "When Galactus enters, exile target permanent.").targets(&[targets::PERMANENT])],
    attack_requirements_on_players: &[galactus_attacks_an_opponent_with_the_most_life],
    ..oracle::GALACTUS_DEVOURER_OF_WORLDS
};
