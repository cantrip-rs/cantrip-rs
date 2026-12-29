use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. If it's an Angel, put two +1/+1 counters on it." (CR
/// 400.7, 608.2c): whether it is an Angel is read after it has returned, as it is on the battlefield (the ruling), through the
/// words of this card (CR 612.2).
fn return_and_grow_an_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    g.end_sentence();
    if g.is_on_battlefield(returned) && g.chars(returned).has_subtype(g.words(item.object).subtype(Subtype::Angel)) {
        g.add_counters(returned, CounterKind::PlusOne, 2);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD], return_and_grow_an_angel),
    ..oracle::DEFY_DEATH
};
