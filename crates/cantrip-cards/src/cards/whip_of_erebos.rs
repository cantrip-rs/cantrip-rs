use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step.
/// If it would leave the battlefield, exile it instead of putting it anywhere else." (CR 603.7c, 614.1a, 400.7): the delayed exile and
/// the replacement are the Whip's, not abilities of the creature, and end with that object. Nothing if the card did not enter.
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
    statics: &[static_ability(Layer::Ability, statics::your_creatures, statics::have_lifelink, "Creatures you control have lifelink.")],
    abilities: &[ability(
        cost("{2}{B}{B}").and(TAP),
        return_until_the_end_step,
        "{2}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile it instead of putting it anywhere else. Activate only as a sorcery.",
    )
    .sorcery_speed()
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it.")],
    ..oracle::WHIP_OF_EREBOS
};
