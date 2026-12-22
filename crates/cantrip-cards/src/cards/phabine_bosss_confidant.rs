use cantrip_api::*;
use cantrip_mechanics::{effects, parley, statics::{have_haste, your_creature_tokens}, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each player reveals the top card of their library. For each land card revealed this way, you create a 1/1 green and white
/// Citizen creature token. Then creatures you control get +1/+1 until end of turn for each nonland card revealed this way. Then
/// each player draws a card." The Citizens are there for the +1/+1 (CR 608.2c).
fn parley_citizens_and_pump(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let revealed = parley::reveal_top_cards(g);
    let lands = count_u32(revealed.iter().filter(|&&card| g.chars(card).is(CardType::Land)).count());
    let nonland = (count_u32(revealed.len()) - lands) as i32;
    tokens::create(g, item.controller, &tokens::CITIZEN, lands)?;
    effects::pump_creatures_you_control(g, item, nonland, nonland);
    g.end_sentence();
    effects::each_player_draws_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        parley_citizens_and_pump,
        "Parley — At the beginning of combat on your turn, each player reveals the top card of their library. For each land card revealed this way, you create a 1/1 green and white Citizen creature token. Then creatures you control get +1/+1 until end of turn for each nonland card revealed this way. Then each player draws a card.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        your_creature_tokens,
        have_haste,
        "Creature tokens you control have haste.",
    )],
    ..oracle::PHABINE_BOSSS_CONFIDANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN];
