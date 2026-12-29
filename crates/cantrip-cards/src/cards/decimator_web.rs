use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{4}, {T}: Target opponent loses 2 life, gets a poison counter, then mills six cards." (CR 119.3, 122.1, 701.17a, 115.1): the life loss,
/// then the poison counter, then the mill, all to the one targeted opponent. With the target gone the ability does nothing (CR 608.2b).
fn target_opponent_loses_two_gets_poison_then_mills_six(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    g.lose_life(player, 2);
    g.give_poison(player, 1);
    g.mill(player, 6);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{4}").and(TAP), target_opponent_loses_two_gets_poison_then_mills_six,
        "{4}, {T}: Target opponent loses 2 life, gets a poison counter, then mills six cards.").targets(&[targets::OPPONENT])],
    ..oracle::DECIMATOR_WEB
};
