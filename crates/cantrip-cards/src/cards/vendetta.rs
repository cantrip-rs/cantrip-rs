use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets};
use cantrip_oracle as oracle;

/// "Destroy target nonblack creature. It can't be regenerated. You lose life equal to that creature's toughness." (CR 701.8, 701.19c,
/// 608.2h): the toughness is read once the creature is destroyed, as it last was on the battlefield. If it is still there
/// (indestructible, or its umbra armor was destroyed instead), what counts is its toughness now, without that Aura's bonus. With the
/// target gone the spell does nothing at all (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = destroy_target_no_regen(g, item, 0) else { return Ok(()) };
    g.end_sentence();
    let toughness = g.chars(creature).toughness.unwrap_or(0);
    g.lose_life(item.controller, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::NONBLACK_CREATURE], effect),
    ..oracle::VENDETTA
};
