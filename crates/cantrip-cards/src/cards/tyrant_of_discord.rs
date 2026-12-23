use cantrip_api::*;
use cantrip_mechanics::{library, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Target opponent chooses a permanent they control at random and sacrifices it. If a nonland permanent is sacrificed this way,
/// repeat this process" (CR 608.2c, 701.21a): the choice is among all their permanents, one they can't sacrifice included, which
/// is then not sacrificed and ends the process, as a land does (the rulings). What was sacrificed is judged as it last was on the
/// battlefield (CR 608.2h). The player is not targeted again.
fn sacrifices_at_random_until_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(who) = targets::player(g, item, 0) else { return Ok(()) };
    loop {
        let theirs = g.permanents_of(who);
        let Some(chosen) = library::random_of(g, &theirs) else { return Ok(()) };
        let gone = g.sacrifice(who, &[chosen]);
        if !gone.permanents().iter().any(|&permanent| !g.chars(permanent).is(CardType::Land)) {
            return Ok(());
        }
        g.end_sentence();
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        sacrifices_at_random_until_a_land,
        "When this creature enters, target opponent chooses a permanent they control at random and sacrifices it. If a nonland permanent is sacrificed this way, repeat this process.",
    )
    .targets(&[targets::OPPONENT])],
    ..oracle::TYRANT_OF_DISCORD
};
