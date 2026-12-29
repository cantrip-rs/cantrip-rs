use cantrip_api::*;
use cantrip_mechanics::{effects, morph, targets};
use cantrip_oracle as oracle;

/// An attacking or blocking creature with flying (CR 506.4, 509.1a): the only creatures the ability may target (CR 115.1).
fn attacking_or_blocking_flyer(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_or_blocking_creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if targets::has_flying_creature(q, id))
}

const ATTACKING_OR_BLOCKING_FLYER: TargetSpec = target(attacking_or_blocking_flyer);

/// Morph {3}{G}{G} (CR 702.37). The ability taps this creature as a cost (CR 602.2b) and deals 5 damage to the target.
pub static CARD: CardDef = CardDef {
    ways: &[morph::way(Cost::mana(mana("{3}{G}{G}")), "Morph {3}{G}{G}")],
    abilities: &[ability(cost("{1}{G}").and(TAP), effects::damage_first_target::<5>, "{1}{G}, {T}: This creature deals 5 damage to target attacking or blocking creature with flying.")
        .targets(&[ATTACKING_OR_BLOCKING_FLYER])],
    ..oracle::VENOMSPOUT_BRACKUS
};
