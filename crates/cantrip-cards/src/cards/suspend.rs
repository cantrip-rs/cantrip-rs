use cantrip_api::*;
use cantrip_mechanics::{suspend, targets};
use cantrip_oracle as oracle;

/// "Exile target creature and put two time counters on it. If it doesn't have suspend, it gains suspend." (CR 406.2, 122.1,
/// 702.62a): nothing more if the card is not in exile afterwards; each card a merged permanent becomes gets the counters and the
/// keyword (CR 731.3c); a card that has suspend keeps its own.
fn exile_and_suspend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let exiled = suspend::exile_all_with_time_counters(g, &[creature], 2);
    g.end_sentence();
    instruction(g, |g| {
        for &card in &exiled {
            suspend::gains_suspend_if_it_lacks_it(g, item.object, card);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], exile_and_suspend), ..oracle::SUSPEND };
