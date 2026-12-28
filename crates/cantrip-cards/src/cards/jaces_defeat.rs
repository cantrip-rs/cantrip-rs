use cantrip_api::*;
use cantrip_mechanics::{counter_target, effects, targets};
use cantrip_oracle as oracle;

/// "Counter target blue spell. If it was a Jace planeswalker spell, scry 2." The spell is judged as it was on the stack, read
/// before it is countered (CR 608.2h), so the Jace check holds even when the counter itself does nothing. "Jace" is a
/// planeswalker type (CR 205.3j).
fn counter_and_scry_two_for_a_jace(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let jace = targets::object(g, item, 0).is_some_and(|spell| g.chars(spell).is(CardType::Planeswalker) && g.chars(spell).has_subtype(Subtype::Jace));
    counter_target(g, item, 0);
    if jace {
        effects::scry(g, item, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::spell_of_either_color::<{ Color::Blue as u8 }, { Color::Blue as u8 }>()], counter_and_scry_two_for_a_jace),
    ..oracle::JACES_DEFEAT
};
