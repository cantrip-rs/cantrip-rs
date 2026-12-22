use cantrip_api::*;
use cantrip_mechanics::{effects, vote};
use cantrip_oracle as oracle;

/// "For each creature with one or more votes, put that many stun counters on it, then tap it": all the counters, then all the
/// taps. The creatures are not targets and may be tapped already (the rulings). With no such creature nobody votes.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let theirs: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|&id| g.controller(id) != item.controller).collect();
    if theirs.is_empty() {
        return Ok(());
    }
    let votes = vote::secretly_for_permanents(g, item, &theirs)?;
    let trapped: Vec<(ObjectId, u32)> = theirs.into_iter().zip(votes).filter(|&(_, votes)| votes > 0).collect();
    let counters: Vec<(ObjectId, CounterKind, i32)> = trapped.iter().map(|&(id, votes)| (id, CounterKind::Stun, votes as i32)).collect();
    g.add_counters_together(&counters);
    let creatures: Vec<ObjectId> = trapped.into_iter().map(|(id, _)| id).collect();
    g.tap_together(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::TRAP_THE_TRESPASSERS };
