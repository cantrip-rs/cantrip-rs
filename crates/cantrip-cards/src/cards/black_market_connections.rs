use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_mechanics::triggers::YOUR_FIRST_MAIN_PHASE;
use cantrip_oracle as oracle;

/// The 3/2 colorless Shapeshifter creature token with changeling (CR 111.1, 702.73a) Black Market Connections makes.
pub static SHAPESHIFTER_3_2: CardDef = CardDef {
    colors: Some(ColorSet::NONE),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(3),
    toughness: Some(2),
    keywords: Keywords::of(&[Keyword::Changeling]),
    text: "Changeling (This creature is every creature type.)",
    ..token!(Shapeshifter)
};

/// "Sell Contraband — Create a Treasure token. You lose 1 life." (CR 111.10a, 119.3)
fn sell_contraband(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_treasure(g, item)?;
    g.lose_life(item.controller, 1);
    Ok(())
}

/// "Buy Information — Draw a card. You lose 2 life." (CR 121.1, 119.3)
fn buy_information(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)?;
    g.lose_life(item.controller, 2);
    Ok(())
}

/// "Hire a Mercenary — Create a 3/2 colorless Shapeshifter creature token with changeling. You lose 3 life." (CR 111.1, 119.3)
fn hire_a_mercenary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SHAPESHIFTER_3_2, 1)?;
    g.lose_life(item.controller, 3);
    Ok(())
}

/// "Choose one or more" (CR 700.2b): the modes are chosen as the ability goes on the stack, and the chosen ones are done in
/// the order printed. The mode names are flavor words with no rules meaning.
static MODAL: ModalDef = modes(&[
    mode(sell_contraband, "Sell Contraband \u{2014} Create a Treasure token. You lose 1 life."),
    mode(buy_information, "Buy Information \u{2014} Draw a card. You lose 2 life."),
    mode(hire_a_mercenary, "Hire a Mercenary \u{2014} Create a 3/2 colorless Shapeshifter creature token with changeling. You lose 3 life."),
])
.choose(1, 3);

/// The Treasure and the Shapeshifter.
pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &SHAPESHIFTER_3_2];

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        YOUR_FIRST_MAIN_PHASE,
        &MODAL,
        "At the beginning of your first main phase, choose one or more \u{2014} create a Treasure token and you lose 1 life; draw a card and you lose 2 life; or create a 3/2 colorless Shapeshifter creature token with changeling and you lose 3 life.",
    )],
    ..oracle::BLACK_MARKET_CONNECTIONS
};
