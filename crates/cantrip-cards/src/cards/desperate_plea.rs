use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets};
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield if its power is less than or equal to the sacrificed
/// creature's power." The powers are compared as this resolves (CR 608.2c): the card's as it is in the graveyard, the
/// sacrificed creature's as it last existed (CR 608.2h). The "if" is no targeting restriction.
fn return_if_small_enough(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let power = g.chars(card).power.unwrap_or(0) as i32;
    if power <= history::sacrificed_creatures_power(g, item.object) {
        effects::return_first_target_to_battlefield(g, item)?;
    }
    Ok(())
}

/// "Choose one or both" (CR 700.2): the modes are carried out in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(return_if_small_enough, "Return target creature card from your graveyard to the battlefield if its power is less than or equal to the sacrificed creature's power.")
        .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
    mode(effects::destroy_first_target, "Destroy target creature.").targets(&[targets::CREATURE]),
])
.choose(1, 2);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    // As an additional cost to cast this spell, sacrifice a creature (CR 118.8).
    additional_cost: Some(Cost::sacrifice(1, targets::filters::creature)),
    ..oracle::DESPERATE_PLEA
};
