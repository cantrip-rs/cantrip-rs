use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target colorless creature" (CR 105.2c, 115.1): a creature on the battlefield of no color.
fn colorless_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).colors.is_empty())
}

/// "Exile target colorless creature. You gain life equal to its power" (CR 608.2h, 119.3): its power as it last was on the
/// battlefield; a power below 0 gains no life (CR 107.1b).
fn exile_it_and_gain_life_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.exile(creature);
    g.end_sentence();
    let power = targets::power_or_last_known(g, creature);
    effects::gain_life(g, item, power)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(colorless_creature)], exile_it_and_gain_life_equal_to_its_power),
    ..oracle::INFERNAL_RECKONING
};
