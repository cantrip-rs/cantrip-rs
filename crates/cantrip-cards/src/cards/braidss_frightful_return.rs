use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets};
use cantrip_oracle as oracle;

const SACRIFICE: Question = Question::new(
    "SacrificeNonlandNontokenOrLoseTwo",
    "sacrifice a nonland, nontoken permanent? If you don't, you lose 2 life and this Saga's controller draws a card",
    "",
    "Sacrifice a permanent",
    "Don't sacrifice",
);

/// I: "You may sacrifice a creature. If you do, each opponent discards a card." (CR 701.21a, 608.2c): the sacrifice is the
/// player's choice as the chapter resolves; the discard follows only if one was sacrificed.
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, select::creature_permanents(select::up_to(1)))?;
    if !sacrificed.is_empty() {
        effects::each_opponent_discards_a_card(g, item)?;
    }
    Ok(())
}

/// III: "Target opponent may sacrifice a nonland, nontoken permanent of their choice. If they don't, they lose 2 life and you draw
/// a card." (CR 118.12, 608.2d): the opponent decides as the chapter resolves; the life loss and the draw happen only on declining.
/// A target that is no longer legal stops the chapter (CR 608.2b), so nobody loses life and nobody draws.
fn chapter_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let sacrificed = g.may_pay(g.item_asker(item, opponent), item.object, sacrifice(1, targets::filters::nonland_nontoken_permanent), &SACRIFICE)?;
    if !sacrificed {
        g.lose_life(opponent, 2);
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} You may sacrifice a creature. If you do, each opponent discards a card."),
        chapter(2, effects::return_first_target_to_hand, "II \u{2014} Return target creature card from your graveyard to your hand.")
            .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD]),
        chapter(3, chapter_three, "III \u{2014} Target opponent may sacrifice a nonland, nontoken permanent of their choice. If they don't, they lose 2 life and you draw a card.")
            .targets(&[targets::OPPONENT]),
    ],
    ..oracle::BRAIDSS_FRIGHTFUL_RETURN
};
