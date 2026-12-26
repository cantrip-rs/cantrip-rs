use cantrip_api::*;
use cantrip_mechanics::{destroy_target_no_regen, targets};
use cantrip_oracle as oracle;

/// "Target attacking or blocking Dragon" (CR 115.1, 508.1, 509.1): an attacking or blocking creature with the Dragon creature type.
fn attacking_or_blocking_dragon(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_or_blocking_creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Dragon)))
}

const ATTACKING_OR_BLOCKING_DRAGON: TargetSpec = target(attacking_or_blocking_dragon);

/// "Destroy target attacking or blocking Dragon. It can't be regenerated. You gain life equal to its power." The power is read
/// before the Dragon is destroyed, as it last existed (CR 608.2h); a power of zero or less gains no life (CR 107.1b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(dragon) = targets::object(g, item, 0) else { return Ok(()) };
    let power = targets::power_or_last_known(g, dragon);
    destroy_target_no_regen(g, item, 0);
    g.gain_life(item.controller, power);
    Ok(())
}

/// "{T}: Destroy target attacking or blocking Dragon. It can't be regenerated. You gain life equal to its power."
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effect, "{T}: Destroy target attacking or blocking Dragon. It can't be regenerated. You gain life equal to its power.")
        .targets(&[ATTACKING_OR_BLOCKING_DRAGON])],
    ..oracle::RASHIDA_SCALEBANE
};
