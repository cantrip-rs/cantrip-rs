use cantrip_api::*;
use cantrip_mechanics::{players, vote};
use cantrip_oracle as oracle;

const MAY_SCRY_TWO: Question = Question::new("Scry", "scry 2?", "", "Scry 2", "Don't scry");

/// "You and each opponent who voted for a choice you voted for may scry 2" (CR 101.4, 701.22c): each of them decides in turn order
/// whether to, then those who do look at the same time and choose in turn order (the ruling). An opponent with several votes is one
/// player, and one who voted for any choice you did is among them.
fn scry_with_those_who_agreed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let agreed = vote::opponents_with_your_vote(g, item);
    let scrying: Vec<PlayerId> = g.state().apnap().filter(|player| *player == item.controller || agreed.contains(player)).collect();
    players::each_may_scry(g, item, &scrying, 2, &MAY_SCRY_TWO)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            vote::PLAYERS_FINISH_VOTING,
            scry_with_those_who_agreed,
            "Whenever players finish voting, you and each opponent who voted for a choice you voted for may scry 2.",
        ),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::MODEL_OF_UNITY
};
