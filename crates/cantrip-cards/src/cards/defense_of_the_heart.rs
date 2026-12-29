use cantrip_api::*;
use cantrip_mechanics::{library, select, triggers};
use cantrip_oracle as oracle;

/// "If an opponent controls three or more creatures": an intervening "if" (CR 603.4), asked as the upkeep begins and again as
/// the ability resolves, of each opponent on their own: any one of them will do (ruling 2023-09-01).
fn an_opponent_controls_three_creatures(q: &dyn Query, asker: &Asker) -> bool {
    q.state()
        .opponents(asker.controller)
        .any(|p| q.permanents_of(p).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).count() >= 3)
}

/// "... sacrifice this enchantment, search your library for up to two creature cards, put those cards onto the battlefield, then
/// shuffle." (CR 701.21a, 701.23, 701.24): the enchantment first; one that has left is not sacrificed and the rest is done all
/// the same (ruling 2023-09-01). Fewer than two may be found (CR 701.23b).
fn sacrifice_and_search(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.sacrifice(item.controller, &[item.object]);
    g.end_sentence();
    library::find_to_battlefield(g, item.controller, item.object, select::creature_cards(select::up_to(2)), false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOUR_UPKEEP,
        sacrifice_and_search,
        "At the beginning of your upkeep, if an opponent controls three or more creatures, sacrifice this enchantment, search your library for up to two creature cards, put those cards onto the battlefield, then shuffle.",
    )
    .condition(an_opponent_controls_three_creatures)],
    ..oracle::DEFENSE_OF_THE_HEART
};
