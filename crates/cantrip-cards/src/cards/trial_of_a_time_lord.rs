use cantrip_api::*;
use cantrip_mechanics::{exile_target_until_leaves_effect, library, targets, vote};
use cantrip_oracle as oracle;

/// "Target nontoken creature an opponent controls" (CR 115.1, 111.1).
fn nontoken_creature_an_opponent_controls(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    (targets::CREATURE_AN_OPPONENT_CONTROLS.filter)(q, asker, t) && matches!(t, Target::Object(id) if !q.obj(id).token)
}

const NONTOKEN_CREATURE_AN_OPPONENT_CONTROLS: TargetSpec = target(nontoken_creature_an_opponent_controls);

/// "Starting with you, each player votes for innocent or guilty. If guilty gets more votes, the owner of each card exiled with this Saga
/// puts that card on the bottom of their library." (CR 701.38a, 607.2a, 401.4): on a tie or with more votes for innocent nothing happens,
/// and the cards come back as this Saga leaves (CR 610.3; the ruling).
fn vote_for_innocent_or_guilty(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let [innocent, guilty] = vote::for_options::<2>(g, item, &CARD)?;
    if guilty.len() > innocent.len() {
        let exiled = g.exiled_with(g.linked(item));
        library::put_on_owners_libraries(g, item.object, &exiled, LibraryPlace::Bottom)?;
    }
    Ok(())
}

const EXILE: &str = "I, II, III \u{2014} Exile target nontoken creature an opponent controls until this Saga leaves the battlefield.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exile_target_until_leaves_effect, EXILE).targets(&[NONTOKEN_CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(2, exile_target_until_leaves_effect, EXILE).targets(&[NONTOKEN_CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(3, exile_target_until_leaves_effect, EXILE).targets(&[NONTOKEN_CREATURE_AN_OPPONENT_CONTROLS]),
        chapter(4, vote_for_innocent_or_guilty, "IV \u{2014} Starting with you, each player votes for innocent or guilty. If guilty gets more votes, the owner of each card exiled with this Saga puts that card on the bottom of their library."),
    ],
    labels: &["Innocent", "Guilty"],
    ..oracle::TRIAL_OF_A_TIME_LORD
};
