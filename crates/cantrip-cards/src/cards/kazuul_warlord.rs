use cantrip_api::*;
use cantrip_mechanics::{effects, lands, triggers::this_or_another_of_subtype_you_control_enters};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("PutCounters", "put a +1/+1 counter on each Ally creature you control?", "", "Put counters", "Don't");

/// "You may put a +1/+1 counter on each Ally creature you control" (CR 603.5, 122.1): asked as the ability resolves, and if so
/// every creature with the subtype Ally its controller then controls gets one, all at once, the word read through this card's
/// text (CR 612.2). Where there are none, or none can have the counter (Solemnity), there is nothing to choose
/// (CR 608.2d).
fn counter_on_each_ally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ally = g.words(item.object).subtype(Subtype::Ally);
    let allies: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(ally))
        .collect();
    if allies.iter().all(|&id| g.counters_banned(id, item.controller, CounterKind::PlusOne)) {
        return Ok(());
    }
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        effects::counters_on_each_creature_of_subtype_you_control(g, item, Subtype::Ally, CounterKind::PlusOne, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        counter_on_each_ally,
        "Whenever this creature or another Ally you control enters, you may put a +1/+1 counter on each Ally creature you control.",
    )],
    ..oracle::KAZUUL_WARLORD
};
