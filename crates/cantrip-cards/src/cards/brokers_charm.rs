use cantrip_api::*;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to target creature or
/// planeswalker an opponent controls." (CR 608.2b, 608.2c, 120.3): the pump comes first, so the damage is the power it has now.
fn pump_then_bite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    fight::pump_first_target_then_it_bites_second(g, item, 1, 0);
    Ok(())
}

/// "Draw two cards" (CR 121.1).
fn draw_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 2)
}

static MODAL: ModalDef = modes(&[
    mode(pump_then_bite, "Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to target creature or planeswalker an opponent controls.")
        .targets(&[targets::CREATURE_YOU_CONTROL, targets::CREATURE_OR_PLANESWALKER_AN_OPPONENT_CONTROLS]),
    mode(effects::destroy_first_target, "Destroy target enchantment.").targets(&[targets::ENCHANTMENT]),
    mode(draw_two, "Draw two cards."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BROKERS_CHARM };
