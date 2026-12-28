use cantrip_api::*;
use cantrip_mechanics::{copy, targets};
use cantrip_oracle as oracle;

/// "Instant or sorcery spell that targets you" (CR 115.1): an instant or sorcery spell on the stack with you among its targets. The
/// target is asked again as the ability resolves (CR 608.2b), so a spell that no longer targets you is not copied.
fn instant_or_sorcery_spell_that_targets_you(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::instant_or_sorcery_spell_filter(q, asker, t)
        && targets::spell_with_a_target(q, t, |target| target == Target::Player(asker.controller))
}

/// "{1}{U/R}{U/R}: Copy target instant or sorcery spell that targets you. You may choose new targets for the copy." (CR 602.1a,
/// 707.10c): an ordinary activated ability of this permanent, copying the spell it targets with the copy's targets open to change.
pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U/R}{U/R}"),
        copy::copy_target_spell,
        "{1}{U/R}{U/R}: Copy target instant or sorcery spell that targets you. You may choose new targets for the copy.",
    )
    .targets(&[target(instant_or_sorcery_spell_that_targets_you)])],
    ..oracle::MIRROR_SHEEN
};
