use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Defending player controls the most creatures or is tied for the most" (CR 509.1b, 802.2a): the player this creature attacks, or
/// whose planeswalker or battle it attacks, compared with every player still in the game, its own controller among them.
fn defending_player_has_the_most_creatures(q: &dyn Query, attacker: ObjectId) -> bool {
    let creatures = |p: PlayerId| q.permanents_of(p).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).count();
    q.defending_player(attacker).is_some_and(|defending| {
        let theirs = creatures(defending);
        q.state().apnap().all(|p| creatures(p) <= theirs)
    })
}

/// "This creature can't be blocked as long as ..." (CR 509.1b): judged as blockers are declared, and only then: a block already made
/// stays whatever the players control afterwards (the ruling).
fn may_block(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    attacker != source || !defending_player_has_the_most_creatures(q, attacker)
}

pub static CARD: CardDef = CardDef { block_rules: &[may_block], ..oracle::HOODED_HORROR };
