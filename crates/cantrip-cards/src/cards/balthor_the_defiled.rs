use cantrip_api::*;
use cantrip_mechanics::{lands, statics};
use cantrip_oracle as oracle;

/// "Each player returns all black and all red creature cards from their graveyard to the battlefield." (CR 400.7, 101.4,
/// 105.2): every creature card in every graveyard that is black or red, or both (once), enters at once under its owner's
/// control. The color words are read through Balthor's text, as he last was (CR 612.2, 608.2h): he has been exiled as the cost.
fn each_player_returns_black_and_red_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let (black, red) = (words.color(Color::Black), words.color(Color::Red));
    let mut returning = Vec::new();
    for player in g.state().apnap().collect::<Vec<_>>() {
        returning.extend(g.state().graveyard_cards(player).filter(|&card| {
            let chars = g.chars(card);
            chars.is(CardType::Creature) && (chars.colors.has(black) || chars.colors.has(red))
        }).map(|card| (card, player)));
    }
    g.put_all_onto_battlefield(&returning)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{B}{B}{B}").and(EXILE_THIS),
        each_player_returns_black_and_red_creatures,
        "{B}{B}{B}, Exile Balthor: Each player returns all black and all red creature cards from their graveyard to the battlefield.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        statics::all_creatures_of_subtype::<{ lands::sub(Subtype::Minion) }>,
        statics::plus_pt::<1, 1>,
        "Minion creatures get +1/+1.",
    )],
    ..oracle::BALTHOR_THE_DEFILED
};
