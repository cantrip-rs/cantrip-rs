use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "Each player who controls fewer lands than the player who controls the most lands searches their library for a number of basic land
/// cards less than or equal to the difference, puts those cards onto the battlefield tapped, then shuffles." The lands are counted as
/// this resolves, and all the cards enter together (the ruling).
fn catch_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands_of: Vec<(PlayerId, u32)> = g
        .state()
        .apnap()
        .map(|p| (p, count_u32(g.permanents_of(p).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).count())))
        .collect();
    let most = lands_of.iter().map(|&(_, n)| n).max().unwrap_or(0);
    let searchers: Vec<(PlayerId, u32)> = lands_of.into_iter().filter(|&(_, n)| n < most).map(|(p, n)| (p, most - n)).collect();
    lands::each_searches_basic_lands_together(g, &searchers, item.object, true)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        catch_up,
        "When this creature enters, each player who controls fewer lands than the player who controls the most lands searches their library for a number of basic land cards less than or equal to the difference, puts those cards onto the battlefield tapped, then shuffles.",
    )],
    ..oracle::SCHOLARSHIP_SPONSOR
};
