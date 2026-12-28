use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{effects, exile_this_then_return_it_front_face_up, exile_this_then_return_it_transformed_under_its_owners_control, targets};
use cantrip_oracle as oracle;

/// "Tap all lands your opponents control. Exile Shiva, then return it to the battlefield (front face up)" (CR 701.26a, 712.11):
/// the lands are tapped as one event, then Shiva is exiled and returns as a new object, Jill (CR 400.7), under the control of
/// this ability's controller, whoever owns her (CR 110.2a), and her enters trigger happens again. Shiva is exiled only if she is
/// still the permanent that chapter III triggered for.
fn cold_snap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let lands: Vec<ObjectId> = opponents.into_iter().flat_map(|p| g.permanents_of(p)).filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.tap_together(&lands);
    exile_this_then_return_it_front_face_up(g, item)
}

pub static BACK: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::target_creature_cant_be_blocked_this_turn, "I \u{2014} Mesmerize \u{2014} Target creature can't be blocked this turn.").targets(&[targets::CREATURE]),
        chapter(2, effects::target_creature_cant_be_blocked_this_turn, "II \u{2014} Mesmerize \u{2014} Target creature can't be blocked this turn.").targets(&[targets::CREATURE]),
        chapter(3, cold_snap, "III \u{2014} Cold Snap \u{2014} Tap all lands your opponents control. Exile Shiva, then return it to the battlefield (front face up)."),
    ],
    ..oracle::SHIVA_WARDEN_OF_ICE
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::return_first_target_to_hand, "When Jill enters, return up to one other target nonland permanent to its owner's hand.")
            .targets(&[up_to_one(targets::other_nonland_permanent_filter)]),
        ability(cost("{3}{U}{U}, {T}"), exile_this_then_return_it_transformed_under_its_owners_control, "{3}{U}{U}, {T}: Exile Jill, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.")
            .sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::JILL_SHIVAS_DOMINANT
};
