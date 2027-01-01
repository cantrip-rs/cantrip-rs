use cantrip_api::*;
use cantrip_mechanics::{effects, sacrifice_chosen, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of each player's upkeep, that player sacrifices a permanent of their choice for each soot counter on this
/// artifact." (CR 701.21a, 608.2h): the counters are read as the ability resolves, of a Smokestack that has left as it last
/// was. A player with fewer permanents sacrifices all they can (the 2004-10-04 ruling).
fn sacrifice_for_each_soot_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let soot = g.obj(item.object).counters(CounterKind::Soot) as u32;
    sacrifice_chosen(g, player, item.object, soot, |_| true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_UPKEEP,
            effects::may_put_a_counter_on_this::<{ CounterKind::Soot as usize }>,
            "At the beginning of your upkeep, you may put a soot counter on this artifact.",
        ),
        triggered(
            triggers::EACH_PLAYERS_UPKEEP,
            sacrifice_for_each_soot_counter,
            "At the beginning of each player's upkeep, that player sacrifices a permanent of their choice for each soot counter on this artifact.",
        ),
    ],
    ..oracle::SMOKESTACK
};
