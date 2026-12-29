use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "Exile target creature. Put X +1/+1 counters on a commander creature you control, where X is the power of the creature exiled
/// this way." (CR 406.2, 608.2h, 903.3d): X is its power as it last existed; the commander is chosen as the spell resolves, not
/// targeted, and with none there is nothing to choose.
fn exile_and_grow_a_commander(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let x = targets::power_or_last_known(g, creature).max(0);
    g.exile(creature);
    g.end_sentence();
    let commanders: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.obj(id).commander && g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::select(
        g,
        item.controller,
        item.object,
        Purpose::PutCounters(CounterKind::PlusOne, u8::try_from(x).unwrap_or(u8::MAX)),
        commanders,
        select::cards(select::exactly(1)).called("commander creature"),
    )?;
    if let Some(&commander) = chosen.first() {
        g.add_counters(commander, CounterKind::PlusOne, x);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], exile_and_grow_a_commander), ..oracle::ASTARIONS_THIRST };
