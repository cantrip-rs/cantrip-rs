use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "... unless it's attacking or blocking" (CR 506.4, 604.1): this creature while it is neither. It stays an attacking or blocking
/// creature until the end of combat step is over (the ruling).
fn itself_not_attacking_or_blocking(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, chars: &Chars) -> bool {
    source == affected && !statics::itself_while_attacking(q, source, affected, chars) && !q.state().blockers.contains(&source)
}

/// "Can't be blocked unless all creatures defending player controls block it" (CR 509.1b): by no fewer than those creatures are, and
/// no other creature can block it. One that is tapped or can't block it is among them, so nothing can then (the ruling).
fn every_creature_of_the_defending_player(q: &dyn Query, source: ObjectId, attacker: ObjectId) -> Option<usize> {
    if attacker != source {
        return None;
    }
    let defending = q.defending_player(source)?;
    Some(q.permanents_of(defending).into_iter().filter(|&p| q.chars(p).is(CardType::Creature)).count())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_not_attacking_or_blocking,
        statics::have_hexproof,
        "Tromokratis has hexproof unless it's attacking or blocking.",
    )],
    blocker_minimums: &[every_creature_of_the_defending_player],
    ..oracle::TROMOKRATIS
};
