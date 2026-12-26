use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature. It can't be regenerated. You lose life equal to that creature's toughness" (CR 701.19c, 608.2h): the
/// toughness is read as the creature last existed, before it is destroyed.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let toughness = g.chars(creature).toughness.unwrap_or(0);
    destroy_target_no_regen(g, item, 0);
    g.lose_life(item.controller, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effect),
    ..oracle::DEVOUR_IN_SHADOW
};
