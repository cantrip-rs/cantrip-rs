use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target colorless creature" (CR 105.2c, 115.1): a creature permanent with no colors, as the layers give them now.
fn colorless_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE.filter)(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_empty())
}

/// "Exile target colorless creature. You gain life equal to its power." (CR 406.2, 119.3, 608.2h): the power is the creature's as
/// it last was on the battlefield (the ruling); a negative one gains nothing (CR 107.1b, the ruling).
fn infernal_reckoning(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile(creature);
    g.end_sentence();
    let power = targets::power_or_last_known(g, creature);
    effects::gain_life(g, item, power)
}

pub static CARD: CardDef = CardDef { spell: spell(&[target(colorless_creature)], infernal_reckoning), ..oracle::INFERNAL_RECKONING };
