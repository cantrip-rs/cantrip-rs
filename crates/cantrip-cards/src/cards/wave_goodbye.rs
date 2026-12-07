use cantrip_api::*;
use cantrip_mechanics::effects::creatures_on_the_battlefield;
use cantrip_oracle as oracle;

/// "Return each creature without a +1/+1 counter on it to its owner's hand." Every creature on the battlefield, whoever
/// controls it, that has no +1/+1 counter as the spell resolves goes in one simultaneous move (CR 608.2f, 400.3); a
/// token returned ceases to exist (CR 111.7).
fn effect(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| g.obj(id).counters(CounterKind::PlusOne) == 0)
        .collect();
    g.return_to_hand(&creatures);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::WAVE_GOODBYE };
