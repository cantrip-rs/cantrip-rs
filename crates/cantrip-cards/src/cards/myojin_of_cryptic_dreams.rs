use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Copy target permanent spell you control three times. (The copies become tokens.)" (CR 707.10, 608.3f). Each copy keeps the
/// targets of the spell it copies: the text has no "You may choose new targets for the copy" (CR 707.10c).
fn copy_target_permanent_spell_three_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    g.copy_spell_times(spell, item.controller, false, 3)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters_if_cast_from_your_hand::<{ CounterKind::Indestructible as usize }, 1>),
    abilities: &[ability(
        remove_counters(CounterKind::Indestructible, 1),
        copy_target_permanent_spell_three_times,
        "Remove an indestructible counter from Myojin of Cryptic Dreams: Copy target permanent spell you control three times. (The copies become tokens.)",
    )
    .targets(&[targets::PERMANENT_SPELL_YOU_CONTROL])],
    ..oracle::MYOJIN_OF_CRYPTIC_DREAMS
};
