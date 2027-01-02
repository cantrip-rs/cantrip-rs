use cantrip_api::*;
use cantrip_mechanics::{choose, select, tokens};
use cantrip_oracle as oracle;

/// "Create two 1/1 blue Fish creature tokens [...]. Then for each kind of counter among creatures you control, put a counter of that
/// kind on either of those tokens." (CR 111.2, 122.1, 608.2c-d): the kinds are read once, with the tokens there; each kind goes on the
/// token its controller chooses for it, all of them put on together.
fn fish_with_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let fish = tokens::create(g, you, &tokens::UNBLOCKABLE_FISH, 2)?;
    g.end_sentence();
    let creatures: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let kinds: Vec<CounterKind> = CounterKind::ALL.into_iter().filter(|&kind| creatures.iter().any(|&id| g.obj(id).counters(kind) > 0)).collect();
    let mut puts = Vec::new();
    for kind in kinds {
        if let Some(&chosen) = choose::select(g, you, item.object, Purpose::PutCounters(kind, 1), fish.clone(), select::creature_permanents(select::exactly(1)))?.first() {
            puts.push((chosen, kind, 1));
        }
    }
    g.add_counters_together(&puts);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], fish_with_counters),
    ..oracle::EXOTIC_PETS
};

pub static EXTRA: &[&CardDef] = &[&tokens::UNBLOCKABLE_FISH];
