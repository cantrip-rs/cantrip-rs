use cantrip_api::*;
use cantrip_mechanics::{effects, lands, regenerate, targets, triggers};
use cantrip_oracle as oracle;

/// "Another target Vampire" (CR 115.1, 205.3m): a permanent that is a Vampire as the layers make it, of any controller, other
/// than this creature. It need not be a creature.
fn another_vampire(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t != Target::Object(asker.source) && targets::permanent_of_subtype::<{ lands::sub(Subtype::Vampire) }>(q, asker, t)
}

/// "Whenever a creature dealt damage by Baron Sengir this turn dies, put a +2/+2 counter on Baron Sengir." (CR 603.2, 122.1) and
/// "{T}: Regenerate another target Vampire." (CR 701.19a, 602.2): the tap cost is paid on activation, and the regeneration shield goes
/// on the Vampire chosen. Flying (CR 702.9b) comes from the card's oracle keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::CREATURE_DEALT_DAMAGE_BY_THIS_DIES,
            effects::counters_on_self::<{ CounterKind::Plus2Plus2 as usize }, 1>,
            "Whenever a creature dealt damage by Baron Sengir this turn dies, put a +2/+2 counter on Baron Sengir.",
        ),
        ability(TAP, regenerate::target_effect, "{T}: Regenerate another target Vampire.").targets(&[target(another_vampire)]),
    ],
    ..oracle::BARON_SENGIR
};
