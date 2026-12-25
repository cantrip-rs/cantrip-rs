use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with flying blocked by this creature" (CR 115.1, 702.9, 509.1g): a creature this one is blocking that has flying,
/// asked as the ability is activated and again as it resolves (CR 608.2b).
fn creature_with_flying_blocked_by_this(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_IT_IS_BLOCKING.filter)(q, asker, t) && matches!(t, Target::Object(id) if targets::has_flying_creature(q, id))
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        effects::tap_target_it_doesnt_untap_while_this_remains_tapped,
        "{T}: Tap target creature with flying blocked by this creature. That creature doesn't untap during its controller's untap step for as long as this creature remains tapped.",
    )
    .targets(&[target(creature_with_flying_blocked_by_this)])],
    // "Defender; reach" on one line gives the oracle JSON no keyword list, so both are written here (CR 702.3, 702.17).
    keywords: Keywords::of(&[Keyword::Defender, Keyword::Reach]),
    may_not_untap: true,
    ..oracle::WHIP_VINE
};
