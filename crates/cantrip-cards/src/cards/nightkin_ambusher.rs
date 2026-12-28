use cantrip_api::*;
use cantrip_mechanics::{targets, triggers};
use cantrip_oracle as oracle;

/// "Target player gets four rad counters." (CR 122.1i)
fn four_rad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.give_rad(player, 4);
    Ok(())
}

/// "This creature can't be blocked as long as defending player has a rad counter." (CR 509.1b, 508.5): the player this creature is
/// attacking, or whose planeswalker or battle it attacks, as blockers are declared; once blocked it stays blocked.
fn no_block_against_an_irradiated_player(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    !(attacker == source && q.defending_player(attacker).is_some_and(|p| q.state().player(p).rad() > 0))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2}"),
        triggered(triggers::THIS_ENTERS, four_rad, "When this creature enters, target player gets four rad counters.").targets(&[targets::PLAYER]),
    ],
    block_rules: &[no_block_against_an_irradiated_player],
    ..oracle::NIGHTKIN_AMBUSHER
};
