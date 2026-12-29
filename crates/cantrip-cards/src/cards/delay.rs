use cantrip_api::*;
use cantrip_mechanics::{counter_into_exile, suspend, targets};
use cantrip_oracle as oracle;

/// "Counter target spell. If the spell is countered this way, exile it with three time counters on it instead of putting it into
/// its owner's graveyard. If it doesn't have suspend, it gains suspend." (CR 701.6a, 614.1a, 702.62a): a spell that can't be
/// countered stays and gets nothing; a copy ceases to exist.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    if let Some(card) = counter_into_exile(g, spell) {
        g.add_counters(card, CounterKind::Time, 3);
        g.end_sentence();
        suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::SPELL], effect), ..oracle::DELAY };
