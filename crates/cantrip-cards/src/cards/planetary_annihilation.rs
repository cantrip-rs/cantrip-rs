use cantrip_api::*;
use cantrip_mechanics::{choose, each_player_keeps, effects, select};
use cantrip_oracle as oracle;

/// "Each player chooses six lands they control": exactly six. A player who controls six or fewer keeps them all and is not
/// asked.
fn keep_six(g: &mut dyn Game, who: PlayerId, source: ObjectId, theirs: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    if theirs.len() <= 6 {
        return Ok(theirs.to_vec());
    }
    choose::select(g, who, source, Purpose::Keep, theirs.to_vec(), select::cards(select::exactly(6)).called("land"))
}

/// "Each player chooses six lands they control, then sacrifices the rest. Planetary Annihilation deals 6 damage to each
/// creature." (CR 101.4, 701.21a, 120.3): the choices in turn order, one sacrifice of the rest, then the damage.
fn annihilate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_keeps(g, |c| c.is(CardType::Land), |g, who, lands| keep_six(g, who, item.object, lands))?;
    g.end_sentence();
    effects::damage_each_creature(g, item, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], annihilate), ..oracle::PLANETARY_ANNIHILATION };
