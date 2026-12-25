use cantrip_api::*;
use cantrip_mechanics::{choose, each_player_keeps, select};
use cantrip_oracle as oracle;

/// "Each player chooses three permanents they control": exactly three. A player who controls three or fewer keeps them all and
/// is not asked.
fn keep_three(g: &mut dyn Game, who: PlayerId, source: ObjectId, theirs: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    if theirs.len() <= 3 {
        return Ok(theirs.to_vec());
    }
    choose::select(g, who, source, Purpose::Keep, theirs.to_vec(), select::cards(select::exactly(3)).called("permanent"))
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| each_player_keeps(g, |_| true, |g, who, permanents| keep_three(g, who, item.object, permanents))),
    ..oracle::RAZIAS_PURIFICATION
};
