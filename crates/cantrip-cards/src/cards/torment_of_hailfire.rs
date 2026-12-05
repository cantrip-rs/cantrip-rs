use cantrip_api::*;
use cantrip_mechanics::players;
use cantrip_mechanics::targets::filters::nonland;
use cantrip_oracle as oracle;

/// "Repeat the following process X times. Each opponent loses 3 life unless that player sacrifices a nonland permanent of
/// their choice or discards a card." (CR 107.3, 608.2c): the process is done X times, each time whole before the next - each
/// opponent in turn order chooses once, knowing what earlier opponents chose (CR 101.4, 101.4b), and then every sacrifice,
/// discard and loss of life of that time happens together (`players::each_opponent_loses_life_unless_sacrifices_or_discards`,
/// once). The next time sees what the last one did (the rulings); state-based actions are not checked between them (CR
/// 704.3), so an opponent at 0 life is still asked. X of 0 does nothing.
fn repeat_x_times(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for _ in 0..item.x {
        players::each_opponent_loses_life_unless_sacrifices_or_discards(g, item, &CARD, nonland, 1, 3)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], repeat_x_times),
    labels: &["Sacrifice a nonland permanent", "Discard a card", "Lose 3 life"],
    ..oracle::TORMENT_OF_HAILFIRE
};
