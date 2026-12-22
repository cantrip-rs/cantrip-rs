use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, fight, targets};
use cantrip_oracle as oracle;

/// "Target land with an activated ability that isn't a mana ability" (CR 115.1, 602.1, 605.1a): every activated ability the land has
/// now counts, a granted one included; a special action is no ability (CR 116.2).
fn land_with_a_nonmana_activated_ability(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::land_filter(q, asker, t)
        && matches!(t, Target::Object(id) if q.chars(id).abilities().any(|a| {
            q.activated_ability(a).is_some_and(|def| !def.special_action && !def.is_mana_ability())
        }))
}

static MODAL: ModalDef = modes(&[
    mode(fight::this_fights_first_target, "This creature fights target creature you don't control.").targets(&[targets::CREATURE_YOU_DONT_CONTROL]),
    mode(effects::destroy_first_target, "Destroy target land with an activated ability that isn't a mana ability.")
        .targets(&[target(land_with_a_nonmana_activated_ability)]),
])
.choose(0, 1);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose up to one \u{2014}\n\u{2022} This creature fights target creature you don't control.\n\u{2022} Destroy target land with an activated ability that isn't a mana ability.",
    )],
    ..oracle::RAVAGER_WURM
};
