use cantrip_api::*;
use cantrip_mechanics::{choose, effects, players, select, targets};
use cantrip_oracle as oracle;

/// III — "Each player chooses three nonland permanents they control. Destroy all other nonland permanents." (CR 101.4, 608.2d,
/// 701.8a): in turn order from the active player, each player keeps as many as three nonland permanents they control (all of
/// them, when they control fewer), knowing what the players before them kept; nothing is destroyed until every choice is made,
/// and then every nonland permanent not kept is destroyed at once. This Saga is still on the battlefield, so it may be kept or
/// destroyed like any other nonland permanent its controller has. `keep_creatures.rs` does the same choice for creatures (sacrifice).
fn each_player_keeps_three_nonland_permanents_and_destroys_the_rest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::Selection::of(select::as_many_as_can(3), &[select::NONLAND]).called("nonland permanent");
    let mut doomed: Vec<ObjectId> = Vec::new();
    let all: Vec<PlayerId> = g.state().apnap().collect();
    players::each_in_turn(g, &all, |g, who| {
        let nonland: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
        let kept = choose::select(g, who, item.object, Purpose::Keep, nonland.clone(), rule.clone())?;
        doomed.extend(nonland.into_iter().filter(|id| !kept.contains(id)));
        Ok(())
    })?;
    g.destroy_all(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, effects::you_and_first_target_player_each_draw::<2>, "I — You and target opponent each draw two cards.")
            .targets(&[targets::OPPONENT]),
        chapter(2, effects::exile_first_target, "II — Exile target artifact an opponent controls.")
            .targets(&[targets::ARTIFACT_AN_OPPONENT_CONTROLS]),
        chapter(
            3,
            each_player_keeps_three_nonland_permanents_and_destroys_the_rest,
            "III — Each player chooses three nonland permanents they control. Destroy all other nonland permanents.",
        ),
    ],
    ..oracle::FALL_OF_THE_FIRST_CIVILIZATION
};
