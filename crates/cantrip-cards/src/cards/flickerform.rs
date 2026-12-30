use cantrip_api::*;
use cantrip_mechanics::{attach, delayed, targets};
use cantrip_oracle as oracle;

/// "Exile enchanted creature and all Auras attached to it. At the beginning of the next end step, return that card ...": the
/// creature this is attached to, or was as it last existed if it has left (CR 608.2h), and every Aura on it - this one, another
/// Flickerform, an opponent's - are exiled together, and the delayed triggered ability is about those (CR 603.7c). Nothing happens
/// if that creature is no longer there.
fn exile_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = g.last_attached_to(item.object).filter(|&creature| g.is_on_battlefield(creature)) else { return Ok(()) };
    let carried = attach::exile_with_its_auras(g, item.object, creature);
    delayed::at_next_end_step_about(g, item, 0, &carried);
    Ok(())
}

/// The creature's card, untapped and as a new object, then the Auras that can enchant it; the rest stay exiled (the rulings).
fn return_them(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attach::return_exiled_with_its_auras(g, item, false, &[])
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[ability(
        cost("{2}{W}{W}"),
        exile_them,
        "{2}{W}{W}: Exile enchanted creature and all Auras attached to it. At the beginning of the next end step, return that card to the battlefield under its owner's control. If you do, return the other cards exiled this way to the battlefield under their owners' control attached to that creature.",
    )],
    delayed: &[delayed_trigger(
        return_them,
        "Return that card to the battlefield under its owner's control. If you do, return the other cards exiled this way to the battlefield under their owners' control attached to that creature.",
    )],
    ..oracle::FLICKERFORM
};
