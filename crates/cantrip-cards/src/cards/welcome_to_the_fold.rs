use cantrip_api::*;
use cantrip_mechanics::{madness, targets};
use cantrip_oracle as oracle;

/// "Gain control of target creature if its toughness is 2 or less. If this spell's madness cost was paid, instead gain control of
/// that creature if its toughness is X or less." (CR 608.2c, 613.1b): any creature is a legal target, and its toughness is
/// judged only as the spell resolves (the ruling). X is the one announced for the madness cost. The control lasts for good (CR 611.2a).
fn gain_control_if_small_enough(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let most = if madness::paid(g, item.object) { item.x as i32 } else { 2 };
    if g.chars(creature).toughness.is_some_and(|toughness| toughness <= most) {
        g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], gain_control_if_small_enough),
    madness: Some(mana("{X}{U}{U}")),
    ..oracle::WELCOME_TO_THE_FOLD
};
