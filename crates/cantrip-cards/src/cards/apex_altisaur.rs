use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers};
use cantrip_oracle as oracle;

/// Both abilities fight (CR 701.14a) the ability's one optional target, a creature its controller doesn't control, with the
/// source; with no target chosen, or the source no longer a creature on the battlefield as it resolves, nothing fights (CR 701.14b),
/// and an illegal target leaves the ability unresolved (CR 608.2b). Enrage is an ability word (CR 207.2c): "is dealt damage"
/// triggers once for the damage dealt to it at once, however many sources dealt it (CR 510.2, 603.2c: `sums_per_subject`), and
/// never for damage that is prevented (CR 603.2g); a fight's damage triggers it again, as often as the chain goes on.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            fight::this_fights_first_target,
            "When this creature enters, it fights up to one target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()]),
        triggered(
            triggers::THIS_DEALT_DAMAGE,
            fight::this_fights_first_target,
            "Enrage \u{2014} Whenever this creature is dealt damage, it fights up to one target creature you don't control.",
        )
        .targets(&[targets::CREATURE_YOU_DONT_CONTROL.optional()])
        .sums_per_subject(),
    ],
    ..oracle::APEX_ALTISAUR
};
