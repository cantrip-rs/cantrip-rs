use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature with defender" (CR 115.1, 702.3a), as the creature's abilities are now.
fn creature_with_defender(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if q.chars(id).keywords.has(Keyword::Defender))
}

/// "Choose one —" (CR 700.2): one mode, its target chosen as the spell is cast (CR 601.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::destroy_first_target, "Destroy target artifact.").targets(&[targets::ARTIFACT]),
    mode(effects::destroy_first_target, "Destroy target creature with defender.").targets(&[target(creature_with_defender)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::DEFACE };
