use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Human creature dies" (CR 700.4, 603.10a): any controller's creature other than this one that was a Human as it
/// last was on the battlefield, the word read through this card's text (CR 612).
fn another_human_creature_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::dying(q, source, triggers::Which::Another, event, |q, old| {
        let died = q.chars(old);
        died.is(CardType::Creature) && died.has_subtype(q.words(source).subtype(Subtype::Human))
    })?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::ZONE_CHANGE, another_human_creature_dies),
        effects::plus_one_counter_on_this,
        "Whenever another Human creature dies, put a +1/+1 counter on this creature.",
    )],
    ..oracle::VILLAGE_CANNIBALS
};
