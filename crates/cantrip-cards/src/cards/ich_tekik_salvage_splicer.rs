use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Put a +1/+1 counter on Ich-Tekik and a +1/+1 counter on each Golem you control" (CR 122.1, 608.2c): one
/// instruction, so all the counters are put at once. Ich-Tekik gets none if it has left the battlefield, and the Golems still get
/// theirs (CR 400.7, the ruling); an Ich-Tekik that has become a Golem gets both. "Golem" is read through the words of its text
/// (CR 612.2), on the permanents its controller controls as the ability resolves.
fn counter_on_ich_tekik_and_each_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let golem = g.words(item.object).subtype(Subtype::Golem);
    let mut permanents = g.permanents_of(item.controller);
    permanents.retain(|&id| g.chars(id).has_subtype(golem));
    permanents.push(item.object);
    let puts: Vec<(ObjectId, CounterKind, i32)> = permanents.into_iter().map(|id| (id, CounterKind::PlusOne, 1)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

/// Partner (CR 702.124a) changes only deck construction and does nothing in play, so the card needs no ability for it.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_phyrexian_golems::<1>,
            "When Ich-Tekik enters, create a 3/3 colorless Phyrexian Golem artifact creature token.",
        ),
        triggered(
            when(EventMask::ZONE_CHANGE, triggers::artifact_put_into_a_graveyard_from_the_battlefield),
            counter_on_ich_tekik_and_each_golem,
            "Whenever an artifact is put into a graveyard from the battlefield, put a +1/+1 counter on Ich-Tekik and a +1/+1 counter on each Golem you control.",
        ),
    ],
    ..oracle::ICH_TEKIK_SALVAGE_SPLICER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
