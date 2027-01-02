use cantrip_api::*;
use cantrip_mechanics::{effects, history, mana};
use cantrip_oracle as oracle;

/// "Activate only if a non-Skeleton creature died under your control this turn." (CR 602.5b, 700.4): any creature, a token too, that
/// was no Skeleton as it last was on the battlefield (CR 608.2h), the type read through this card's words (CR 612.2), wherever the
/// card and this one are now.
fn a_non_skeleton_creature_died_under_your_control(q: &dyn Query, asker: &Asker) -> bool {
    let skeleton = q.words(asker.source).subtype(Subtype::Skeleton);
    history::creatures_died_this_turn_that(q, Some(asker.controller), |was| !was.subtypes.has(skeleton)) > 0
}

pub static CARD: CardDef = CardDef {
    // "This creature enters tapped." (CR 614.1c)
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{1}{B}"),
        effects::return_this_card_to_battlefield,
        "{1}{B}: Return this card from your graveyard to the battlefield. Activate only if a non-Skeleton creature died under your control this turn.",
    )
    .from(ZoneKind::Graveyard)
    .condition(a_non_skeleton_creature_died_under_your_control)],
    ..oracle::CULT_CONSCRIPT
};
