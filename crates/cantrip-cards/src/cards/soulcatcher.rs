use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::{self, Which}};
use cantrip_oracle as oracle;

/// "Whenever a creature with flying dies" (CR 700.4, 603.10a): any creature that had flying as it last was on the battlefield (CR 400.7),
/// this one included. Its flying and creature type are the ones it had then.
fn a_creature_with_flying_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::dying(q, source, Which::A, event, |q, id| q.chars(id).is(CardType::Creature) && q.chars(id).has(Keyword::Flying))?;
    Fired::PLAIN
}

/// "Whenever a creature with flying dies, put a +1/+1 counter on this creature."
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, a_creature_with_flying_dies),
        effects::plus_one_counter_on_this,
        "Whenever a creature with flying dies, put a +1/+1 counter on this creature.",
    )],
    ..oracle::SOULCATCHER
};
