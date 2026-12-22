use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Another target snow permanent" (CR 115.1, 205.4g): a permanent with the snow supertype on the battlefield, of either player, that
/// is not this creature. `targets::` has no snow permanent (only snow lands and snow creatures), so the filter is here.
fn another_snow_permanent(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if id != asker.source && q.is_on_battlefield(id) && q.chars(id).supertypes.snow)
}

const ANOTHER_SNOW_PERMANENT: TargetSpec = target(another_snow_permanent);

/// "{T}: Untap another target snow permanent." Rime Tender is itself a snow creature, so the refusal of itself is the real test.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, effects::untap_targets, "{T}: Untap another target snow permanent.").targets(&[ANOTHER_SNOW_PERMANENT])],
    ..oracle::RIME_TENDER
};
