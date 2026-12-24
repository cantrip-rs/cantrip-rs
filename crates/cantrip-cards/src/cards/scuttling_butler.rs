use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::BEGINNING_OF_YOUR_COMBAT};
use cantrip_oracle as oracle;

/// "If you control two or more multicolored permanents" (CR 603.4): an intervening "if", checked as the ability triggers and
/// again as it resolves. A permanent is multicolored when it is two or more colors (CR 105.2b), read off the board as it stands.
fn two_or_more_multicolored_permanents(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().filter(|&id| q.chars(id).colors.0.count_ones() >= 2).count() >= 2
}

pub static CARD: CardDef = CardDef {
    // "At the beginning of combat on your turn, if you control two or more multicolored permanents, this creature gains double
    // strike until end of turn." (CR 603.2, 611.2a): the double strike is granted to this creature only.
    abilities: &[triggered(
        BEGINNING_OF_YOUR_COMBAT,
        |g, item| effects::this_gains_until_end_of_turn(g, item, Keyword::DoubleStrike),
        "At the beginning of combat on your turn, if you control two or more multicolored permanents, this creature gains double strike until end of turn.",
    )
    .condition(two_or_more_multicolored_permanents)],
    ..oracle::SCUTTLING_BUTLER
};
