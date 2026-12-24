use cantrip_api::*;
use cantrip_mechanics::{library::random_of, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// The kinds of counter the Giant can put on itself, in the order the card lists them.
const KINDS: [CounterKind; 10] = [
    CounterKind::Flying,
    CounterKind::FirstStrike,
    CounterKind::Deathtouch,
    CounterKind::Hexproof,
    CounterKind::Lifelink,
    CounterKind::Menace,
    CounterKind::Reach,
    CounterKind::Trample,
    CounterKind::Vigilance,
    CounterKind::PlusOne,
];

/// "choose a kind of counter at random that this creature doesn't have on it ... Put a counter of that kind on this creature."
/// The choice is random, not the player's, so it is made with `random_of` over the kinds it lacks; if it has every
/// kind already, nothing is chosen and nothing is put on it.
fn put_a_counter_of_a_kind_it_lacks(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lacking: Vec<CounterKind> = KINDS.into_iter().filter(|&kind| g.obj(item.object).counters(kind) == 0).collect();
    if let Some(kind) = random_of(g, &lacking) {
        g.add_counters(item.object, kind, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        put_a_counter_of_a_kind_it_lacks,
        "At the beginning of combat on your turn, choose a kind of counter at random that this creature doesn't have on it from among flying, first strike, deathtouch, hexproof, lifelink, menace, reach, trample, vigilance, and +1/+1. Put a counter of that kind on this creature.",
    )],
    ..oracle::CRYSTALLINE_GIANT
};
