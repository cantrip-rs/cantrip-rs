use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return target nonland permanent card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next
/// end step. If it would leave the battlefield, exile it instead of putting it anywhere else." (CR 603.7c, 614.1a, 400.7): the delayed
/// exile and the replacement are not abilities of the permanent, and end with that object. Nothing if the card did not enter.
fn return_until_the_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if !g.is_on_battlefield(returned) {
        return Ok(());
    }
    effects::gain_haste(g, item.object, returned);
    g.exile_on_leave(returned);
    delayed::at_next_end_step(g, item, 0, Target::Object(returned));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::HISTORIC_SPELL_YOU_CAST,
        return_until_the_end_step,
        "Whenever you cast a historic spell, return target nonland permanent card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. (Artifacts, legendaries, and Sagas are historic.)",
    )
    .targets(&[targets::NONLAND_PERMANENT_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it.")],
    ..oracle::MOIRA_AND_TESHAR
};
