use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target attacking creature. You gain life equal to its power." (CR 701.8a, 119.3): the power is the creature's as it last
/// was on the battlefield (CR 608.2h), or its power now if it was not destroyed; a power below 0 gains no life (CR 107.1b). With its
/// only target illegal the spell does nothing (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.destroy(creature);
    g.end_sentence();
    let power = targets::power_or_last_known(g, creature);
    effects::gain_life(g, item, power)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::ATTACKING_CREATURE], effect),
    ..oracle::CHASTISE
};
