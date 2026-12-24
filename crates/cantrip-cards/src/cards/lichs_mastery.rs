use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever you gain life, draw that many cards." (CR 119.3, 121.1): the trigger's `data[0]` is the life gained.
fn draw_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, item.data[0])
}

/// "Whenever you lose life, for each 1 life you lost, exile a permanent you control or a card from your hand or graveyard."
/// (CR 119.3, 701.13a): `data[0]` is the life lost, and that many of the permanents you control, your hand and your graveyard
/// are chosen - as many as there are to take if fewer - and exiled together.
fn exile_one_for_each_life_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut candidates = g.permanents_of(you);
    candidates.extend(g.state().zone(Zone::hand(you)).to_vec());
    candidates.extend(g.state().graveyard_cards(you));
    let chosen = choose::select(
        g,
        you,
        item.object,
        Purpose::Exile,
        candidates,
        Selection::new(select::as_many_as_can(item.data[0])),
    )?;
    g.exile_all(&chosen);
    Ok(())
}

/// "When Lich's Mastery leaves the battlefield, you lose the game." (CR 104.3e)
fn lose_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_game(item.controller);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::YOU_GAIN_LIFE, draw_that_much, "Whenever you gain life, draw that many cards."),
        triggered(
            triggers::YOU_LOSE_LIFE,
            exile_one_for_each_life_lost,
            "Whenever you lose life, for each 1 life you lost, exile a permanent you control or a card from your hand or graveyard.",
        ),
        triggered(triggers::THIS_LEAVES, lose_the_game, "When Lich's Mastery leaves the battlefield, you lose the game."),
    ],
    loss_rules: &[statics::you_cant_lose_the_game],
    ..oracle::LICHS_MASTERY
};
