use cantrip_api::*;
use cantrip_mechanics::{face_down, targets};
use cantrip_oracle as oracle;

/// "Turn target creature face down. It's a 2/2 Cyberman artifact creature" (CR 708.2a): it stays the same object, with its counters,
/// Auras and controller. Nothing happens to one that is face down already (CR 708.2b) or is a double-faced permanent (CR 712.13).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let cyberman = g.card_id(&face_down::CYBERMAN);
    g.turn_face_down(&[creature], cyberman);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], effect), ..oracle::CYBER_CONVERSION };

pub static EXTRA: &[&CardDef] = &[&face_down::CYBERMAN];
