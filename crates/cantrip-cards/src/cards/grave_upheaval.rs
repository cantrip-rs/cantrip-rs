use cantrip_api::*;
use cantrip_mechanics::{effects, targets, typecycling};
use cantrip_oracle as oracle;

/// "Put target creature card from a graveyard onto the battlefield under your control. It gains haste." The card enters under the
/// controller of the spell (CR 608.2b, 400.7) and keeps haste for as long as it is that object. Nothing happens if the target is illegal.
fn put_under_your_control_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.put_onto_battlefield(card, item.controller, false)?;
    effects::gain_haste(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_CARD_IN_A_GRAVEYARD], put_under_your_control_with_haste),
    abilities: &[typecycling::basic_landcycling(
        mana("{2}"),
        "Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)",
    )],
    ..oracle::GRAVE_UPHEAVAL
};
