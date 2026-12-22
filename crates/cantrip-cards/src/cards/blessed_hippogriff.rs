use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target attacking creature without flying" (CR 115.1, 506.4, 702.9): an attacking creature on the battlefield that does not have
/// flying, as the layers have it, chosen as the trigger is put on the stack and still so as it resolves (CR 608.2b).
fn attacking_creature_without_flying(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::attacking_creature_filter(q, asker, t) && matches!(t, Target::Object(id) if !targets::has_flying_creature(q, id))
}

/// "Whenever this creature attacks, target attacking creature without flying gains flying until end of turn." (CR 603.1, 611.2a):
/// the Hippogriff's own flying is from its JSON and not this ability. The granted flying is one continuous effect until the
/// cleanup step; a trigger whose target is no longer a legal target as it resolves does nothing (CR 608.2b), and with no
/// attacking creature without flying to choose it is not put on the stack at all (CR 603.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
        "Whenever this creature attacks, target attacking creature without flying gains flying until end of turn.",
    )
    .targets(&[target(attacking_creature_without_flying)])],
    adventure: Some(&TYRS_BLESSING),
    ..oracle::BLESSED_HIPPOGRIFF
};

/// "Target creature gains indestructible until end of turn." (CR 702.12b, 611.2a). The adventure is an instant (CR 716.3b): it can be
/// cast at any time the player has priority, and it is exiled on resolution, so the creature is cast from exile later (CR 716.3d).
pub static TYRS_BLESSING: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::target_creature_gains_indestructible),
    ..oracle::TYRS_BLESSING
};

pub static EXTRA: &[&CardDef] = &[&TYRS_BLESSING];
