use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, create X 1/1 white Halfling creature tokens and X Food tokens." (CR 111.10b, 107.3m): X is the X it
/// was cast with (0 when it entered some other way), a triggered ability's `counted` being its source's X as it triggered; the
/// Halflings and the Foods are created together, as one event, with the words of the creature's text (CR 612.2a, 612.4).
fn create_x_halflings_and_x_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (halfling, food) = (g.card_id(&tokens::HALFLING), g.card_id(&tokens::FOOD));
    let x = item.counted as usize;
    let mut made = vec![(halfling, you); x];
    made.extend(vec![(food, you); x]);
    g.create_tokens_worded(&made, false, None, g.words(item.object))?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        create_x_halflings_and_x_foods,
        "When this creature enters, create X 1/1 white Halfling creature tokens and X Food tokens.",
    )],
    ..oracle::FARMER_COTTON
};

pub static EXTRA: &[&CardDef] = &[&tokens::HALFLING, &tokens::FOOD];
