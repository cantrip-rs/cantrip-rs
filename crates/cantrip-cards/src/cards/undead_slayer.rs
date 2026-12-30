use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target Skeleton, Vampire, or Zombie" (CR 109.2, 115.1, 205.3m): a permanent with one of those types, whoever controls it,
/// creature or not (a kindred artifact with changeling is all three).
fn skeleton_vampire_or_zombie(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Skeleton, Subtype::Vampire, Subtype::Zombie])
}

/// "{W}, {T}: Exile target Skeleton, Vampire, or Zombie."
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{W}").and(TAP), effects::exile_first_target, "{W}, {T}: Exile target Skeleton, Vampire, or Zombie.")
            .targets(&[target(skeleton_vampire_or_zombie)]),
    ],
    ..oracle::UNDEAD_SLAYER
};
