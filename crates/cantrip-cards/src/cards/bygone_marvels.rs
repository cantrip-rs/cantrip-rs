use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Copy this spell twice. You may choose new targets for the copies." (CR 707.10, 707.10c)
fn copy_this_spell_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.copy_spell_times(item.object, item.controller, true, 2)?;
    Ok(())
}

/// "Return target permanent card from your graveyard to your hand. Exile Bygone Marvels." A copy exiled ceases to exist (CR 707.10a).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_first_target_to_hand(g, item)?;
    g.exile(item.object);
    Ok(())
}

/// "Descend 8" (CR 207.2c) names an intervening "if" (CR 603.4): the graveyard is counted as the spell is cast, when the spell itself
/// is on the stack, and again as the ability resolves.
pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD], effect),
    abilities: &[triggered(
        triggers::CAST_THIS_SPELL,
        copy_this_spell_twice,
        "Descend 8 \u{2014} When you cast this spell, if there are eight or more permanent cards in your graveyard, copy this spell twice. You may choose new targets for the copies.",
    )
    .condition(targets::you_have_permanent_cards_in_graveyard::<8>)],
    ..oracle::BYGONE_MARVELS
};
