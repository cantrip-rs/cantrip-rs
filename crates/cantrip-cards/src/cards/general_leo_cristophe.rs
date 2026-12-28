use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return up to one target creature card ... to the battlefield. Then put a +1/+1 counter on General Leo Cristophe for
/// each creature you control" (CR 608.2c): the creatures are counted after the return, the returned one and Leo
/// included. With no target chosen the counters are still put; with its only target illegal the ability does nothing
/// (CR 608.2b).
fn return_then_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_battlefield(g, item)?;
    g.end_sentence();
    let creatures = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).count();
    g.add_counters(item.object, CounterKind::PlusOne, creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        return_then_counters,
        "When General Leo Cristophe enters, return up to one target creature card with mana value 3 or less from your graveyard to the battlefield. Then put a +1/+1 counter on General Leo Cristophe for each creature you control.",
    )
    .targets(&[targets::CREATURE_CARD_WITH_MANA_VALUE_3_OR_LESS_IN_YOUR_GRAVEYARD.between(0, 1)])],
    ..oracle::GENERAL_LEO_CRISTOPHE
};
