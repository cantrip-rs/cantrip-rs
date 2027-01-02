use cantrip_api::*;
use cantrip_mechanics::protection;
use cantrip_oracle as oracle;

/// "Creatures your opponents control can't have +1/+1 counters put on them." (CR 122.6, 101.2): by an effect, a cost, or as a
/// creature enters with them, judged on the creature as it would have them and under the player who would control it. The counters
/// already on a creature stay (the rulings).
fn no_plus_counters_on_opponents_creatures(q: &dyn Query, asker: &Asker, object: ObjectId, controller: PlayerId, kind: CounterKind) -> bool {
    kind == CounterKind::PlusOne && q.state().opponents(asker.controller).any(|p| p == controller) && q.chars(object).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    statics: &[protection::from::<{ Color::Green as u8 }>("Protection from green")],
    counter_bans: &[no_plus_counters_on_opponents_creatures],
    ..oracle::BLIGHTBEETLE
};
