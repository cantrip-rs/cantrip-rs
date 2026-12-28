use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Return target nonland permanent you don't control to its owner's hand. If its mana value was 2 or less, scry 2." (CR 400.3,
/// 608.2b, 608.2h, 701.22). "Was": its mana value as it last existed on the battlefield (CR 608.2h), read before it leaves. A
/// target no longer legal makes the spell fizzle (CR 608.2b), so neither instruction happens.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let small = g.mana_value(permanent) <= 2;
    effects::return_first_target_to_hand(g, item)?;
    g.end_sentence();
    if small {
        effects::scry(g, item, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONLAND_PERMANENT_YOU_DONT_CONTROL], effect),
    ..oracle::PERILOUS_VOYAGE
};
