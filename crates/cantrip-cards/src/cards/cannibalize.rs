use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

const SAME_CONTROLLER: select::Part = targets::controlled_by_one("controlled by the same player");

/// "Exile one of those creatures and put two +1/+1 counters on the other." (CR 608.2d, 608.2b): the spell's controller chooses
/// which as it resolves (the ruling), among the targets still legal. With one left it must be the one exiled, a choice that is
/// impossible not being offered (CR 608.2d; Barrin's Spite's ruling on the same wording), so "the other", the illegal one, gets
/// nothing.
fn exile_one_grow_the_other(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = targets::legal_objects(g, item);
    let rule = select::Selection::new(select::Count::Exactly(1)).called("creature to exile");
    let chosen = choose::select(g, item.controller, item.object, Purpose::Exile, creatures.clone(), rule)?;
    let Some(&exiled) = chosen.first() else { return Ok(()) };
    g.exile(exiled);
    for other in creatures.into_iter().filter(|&c| c != exiled) {
        g.add_counters(other, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[TargetSpec { min: 2, max: 2, ..targets::CREATURE }.together(SAME_CONTROLLER)], exile_one_grow_the_other),
    ..oracle::CANNIBALIZE
};
