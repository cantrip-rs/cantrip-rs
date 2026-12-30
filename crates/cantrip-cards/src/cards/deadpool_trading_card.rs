use cantrip_api::*;
use cantrip_mechanics::{choose, copy, effects, select, triggers::YOUR_UPKEEP};
use cantrip_oracle as oracle;

/// "As Deadpool enters, you may exchange his text box and another creature's." (CR 614.1c, 614.12a, 701.12h): any player's creature on the
/// battlefield as he would enter, and no target. What he gets says how he enters as well (CR 616.1f, 616.2).
fn may_exchange_text_boxes(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let creatures = copy::others_on_the_battlefield(g, entering, |c| c.is(CardType::Creature));
    let rule = select::cards(select::up_to(1)).called("creature to exchange text boxes with");
    if let Some(&other) = choose::select(g, entering.controller, entering.object, Purpose::Choose, creatures, rule)?.first() {
        g.exchange_text_as_enters(entering, other);
    }
    Ok(())
}

/// "Each other player draws a card." (CR 101.4, 121.2): each player but the ability's controller, in turn order.
fn each_other_player_draws(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    for player in others {
        g.draw(player, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(may_exchange_text_boxes),
    enters_exchanging_text: true,
    abilities: &[
        triggered(YOUR_UPKEEP, effects::you_lose_life::<3>, "At the beginning of your upkeep, you lose 3 life."),
        ability(cost("{3}").and(SACRIFICE_THIS), each_other_player_draws, "{3}, Sacrifice this creature: Each other player draws a card."),
    ],
    ..oracle::DEADPOOL_TRADING_CARD
};
