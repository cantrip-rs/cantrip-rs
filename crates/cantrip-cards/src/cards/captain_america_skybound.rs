use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on each attacking creature. They gain indestructible until end of turn" (CR 122.1, 611.2a): every attacking
/// creature, whoever controls it, as the ability resolves; the counters go on first, then the indestructibility.
fn counter_each_attacker_then_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.is_attacking(id)).collect();
    effects::counters_on_each(g, &attackers, CounterKind::PlusOne, 1);
    g.end_sentence();
    effects::attacking_creatures_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)
}

/// "Whenever Captain America and at least two other creatures attack, put a +1/+1 counter on each attacking creature. They gain
/// indestructible until end of turn."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::this_and_at_least_two_others_attack),
        counter_each_attacker_then_indestructible,
        "Whenever Captain America and at least two other creatures attack, put a +1/+1 counter on each attacking creature. They gain indestructible until end of turn.",
    )],
    ..oracle::CAPTAIN_AMERICA_SKYBOUND
};
