use cantrip_api::*;
use cantrip_mechanics::{affinity, effects, lands, targets::filters};
use cantrip_oracle as oracle;

/// "This creature enters with twice X +1/+1 counters on it" (CR 614.1c, 107.3m): X as it was cast, by any way of casting,
/// and 0 if it wasn't cast.
fn twice_x_counters(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += 2 * entering.x as i32;
    Ok(())
}

/// Trample is a core keyword. "Affinity for Foods" (CR 702.41a) counts the Food permanents the caster controls.
pub static CARD: CardDef = CardDef {
    own_cost_changes: &[affinity::for_creature_type::<{ lands::sub(Subtype::Food) }>],
    enters: Some(twice_x_counters),
    abilities: &[ability(
        cost("{2}").and(Cost::sacrifice(1, filters::food)),
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::Indestructible),
        "{2}, Sacrifice a Food: This creature gains indestructible until end of turn.",
    )],
    ..oracle::BANQUET_GUESTS
};
