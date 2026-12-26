use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Draw a card. Each player mills two cards." (CR 608.2c, 701.17a).
fn draw_and_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    effects::each_player_mills::<2>(g, item)
}

/// "Gain control of all creatures target opponent controls." (CR 611.2a, 611.2c, 613.1b): the creatures they control as it resolves,
/// at once, with no end.
fn take_their_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.gain_control_of_all(item.object, &creatures, item.controller, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), draw_and_mill, "+2: Draw a card. Each player mills two cards."),
        ability(
            loyalty(-5),
            effects::return_first_target_to_battlefield,
            "\u{2212}5: Put target creature card from a graveyard onto the battlefield under your control.",
        )
        .targets(&[targets::CREATURE_CARD_IN_A_GRAVEYARD]),
        ability(loyalty(-11), take_their_creatures, "\u{2212}11: Gain control of all creatures target opponent controls.").targets(&[targets::OPPONENT]),
    ],
    ..oracle::ASHIOK_SCULPTOR_OF_FEARS
};
