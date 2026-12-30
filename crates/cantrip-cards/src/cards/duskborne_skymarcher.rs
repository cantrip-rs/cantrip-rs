use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets};
use cantrip_oracle as oracle;

/// "Target attacking Vampire" (CR 115.1, 506.4, 205.3m): `targets::creature_of_subtype`, any player's, the type read through the words of this
/// creature's text (CR 612.2), that is attacking.
fn attacking_vampire(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_of_subtype::<{ lands::sub(Subtype::Vampire) }>(q, asker, t) && targets::attacking_creature_filter(q, asker, t)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{W}").and(TAP), effects::target_creature_gets::<1, 1>, "{W}, {T}: Target attacking Vampire gets +1/+1 until end of turn.")
        .targets(&[target(attacking_vampire)])],
    ..oracle::DUSKBORNE_SKYMARCHER
};
