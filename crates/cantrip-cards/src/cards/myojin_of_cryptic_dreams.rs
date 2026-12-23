use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Copy target permanent spell you control three times. (The copies become tokens.)" (CR 707.10, 608.3f). Each copy keeps the
/// targets of the spell it copies: the text has no "You may choose new targets for the copy" (CR 707.10c).
fn copy_target_permanent_spell_three_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, 0) else { return Ok(()) };
    for _ in 0..3 {
        g.copy_spell(spell, item.controller, false)?;
    }
    Ok(())
}

/// "Target permanent spell you control" (CR 115.1, 608.2b): a spell on the stack whose card is a permanent card, controlled by the
/// ability's controller (`targets::is_permanent_card` covers artifact, creature, enchantment, land, planeswalker and battle).
fn permanent_spell_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::SPELL.filter)(q, asker, t)
        && matches!(t, Target::Object(id) if targets::is_permanent_card(&q.chars(id)) && q.controller(id) == asker.controller)
}

pub static CARD: CardDef = CardDef {
    enters: Some(effects::enters_with_counters_if_cast_from_your_hand::<{ CounterKind::Indestructible as usize }, 1>),
    abilities: &[ability(
        remove_counters(CounterKind::Indestructible, 1),
        copy_target_permanent_spell_three_times,
        "Remove an indestructible counter from Myojin of Cryptic Dreams: Copy target permanent spell you control three times. (The copies become tokens.)",
    )
    .targets(&[target(permanent_spell_you_control)])],
    ..oracle::MYOJIN_OF_CRYPTIC_DREAMS
};
