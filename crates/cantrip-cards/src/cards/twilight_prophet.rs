use cantrip_api::*;
use cantrip_mechanics::library::reveal_top_to_hand;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_mechanics::you_have_the_citys_blessing;
use cantrip_oracle as oracle;

/// "Reveal the top card of your library and put it into your hand. Each opponent loses X life and you gain X life, where X
/// is that card's mana value." (CR 701.20, 202.3: a land or no mana cost is 0, an {X} counts 0, a split card its halves
/// together.) The gain is X, not the life the opponents actually lost. With nothing to reveal there is no card and no X.
fn reveal_and_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(x) = reveal_top_to_hand(g, you) else { return Ok(()) };
    g.each_opponent_loses_life(you, x as i32);
    g.gain_life(you, x as i32);
    Ok(())
}

/// Flying (a core keyword in the content JSON). "Ascend" (CR 702.131b: the engine gives the city's blessing the moment its
/// controller controls ten or more permanents).
pub static CARD: CardDef = CardDef {
    ascend: true,
    abilities: &[triggered(YOUR_UPKEEP, reveal_and_drain, "At the beginning of your upkeep, if you have the city's blessing, reveal the top card of your library and put it into your hand. Each opponent loses X life and you gain X life, where X is that card's mana value.")
        // Asked as the upkeep begins, so the ability does not trigger at all for a blessing gained later (the ruling), and again as it
        // resolves (CR 603.4).
        .condition(you_have_the_citys_blessing)],
    ..oracle::TWILIGHT_PROPHET
};
