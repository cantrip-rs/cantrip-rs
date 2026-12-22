use cantrip_api::*;
use cantrip_mechanics::{delayed, lands, mana};
use cantrip_oracle as oracle;

/// "{1}, {T}: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Return this land to
/// its owner's hand at the beginning of the next cleanup step." (CR 701.23, 603.7, 514.3a): the delayed ability is set up whether or
/// not a card was found, and is about this land, so a land that has left the battlefield by then is not returned (CR 400.7).
fn search_and_return_at_cleanup(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
    g.end_sentence();
    let this = g.card_id(&CARD);
    g.delayed_trigger(
        DelayedWhen::Step { step: Step::Cleanup, on_turn_of: None },
        item.object,
        item.controller,
        AbilityRef::delayed(this, 0),
        Target::Object(item.object),
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(cost("{1}, {T}"), search_and_return_at_cleanup, "{1}, {T}: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Return this land to its owner's hand at the beginning of the next cleanup step.")],
    delayed: &[delayed_trigger(delayed::return_subject_to_hand, "Return this land to its owner's hand at the beginning of the next cleanup step.")],
    ..oracle::THAWING_GLACIERS
};
