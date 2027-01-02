use cantrip_api::*;
use cantrip_mechanics::{combat, effects, targets};
use cantrip_oracle as oracle;

fn vampire_creature(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    targets::filters::creature(q, asker, id) && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Vampire))
}

/// The target may be one of the Vampires tapped, though its toughness is 0 by then: state-based actions wait until the spell has
/// resolved (CR 704.4; its ruling).
fn shrink_it_then_tap_vampires_to_grow(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets::<-3, -3>(g, item)?;
    g.end_sentence();
    let tapped = combat::tap_any_number_of_yours(g, item, vampire_creature)?;
    let counters: Vec<(ObjectId, CounterKind, i32)> = tapped.into_iter().map(|vampire| (vampire, CounterKind::PlusOne, 1)).collect();
    g.add_counters_together(&counters);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], shrink_it_then_tap_vampires_to_grow), ..oracle::URGE_TO_FEED };
