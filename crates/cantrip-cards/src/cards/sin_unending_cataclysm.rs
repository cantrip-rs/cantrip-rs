use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("RemoveCounters", "remove all counters from which permanents?", "Sin enters with twice as many +1/+1 counters", "Remove", "None");

/// "As Sin enters, remove all counters from any number of artifacts, creatures, and enchantments. Sin enters with X +1/+1
/// counters on it, where X is twice the number of counters removed this way." (CR 614.1c, 614.12): any player's permanents on
/// the battlefield as Sin would enter, not Sin, those with counters offered.
fn remove_counters_as_it_enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let permanents: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let types = g.chars(id);
            id != entering.object
                && g.is_on_battlefield(id)
                && g.obj(id).counters_in_all() > 0
                && (types.is(CardType::Artifact) || types.is(CardType::Creature) || types.is(CardType::Enchantment))
        })
        .collect();
    let rule = select::cards(select::ANY_NUMBER).called("permanent");
    let chosen = choose::select(g, entering.controller, entering.object, Purpose::Ask(&ASK), permanents, rule)?;
    let removed: i32 = chosen.iter().map(|&id| effects::remove_all_counters(g, id)).sum();
    entering.counters[CounterKind::PlusOne as usize] += 2 * removed;
    Ok(())
}

/// "Put its counters on target creature you control, then shuffle this card into its owner's library." (CR 603.10a, 701.24c):
/// every kind it had as it last was, then the card it became goes into the library, which is shuffled either way.
fn move_counters_then_shuffle_back(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::put_its_counters_on_target(g, item)?;
    g.end_sentence();
    // A card that has left the graveyard since stays where it is, and its owner's library is shuffled all the same.
    let cards = g.found_all_after_move(item.object);
    if cards.is_empty() {
        let owner = g.obj(item.object).owner;
        g.shuffle(owner);
    } else {
        g.put_into_library(&cards, LibraryPlace::ShuffledIn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(remove_counters_as_it_enters),
    abilities: &[triggered(
        triggers::THIS_DIES,
        move_counters_then_shuffle_back,
        "When Sin dies, put its counters on target creature you control, then shuffle this card into its owner's library.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::SIN_UNENDING_CATACLYSM
};
