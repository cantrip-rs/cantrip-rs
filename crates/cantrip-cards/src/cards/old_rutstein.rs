use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Mill a card. If a land card is milled this way, create a Treasure token. If a creature card is milled this way, create a 1/1
/// green Insect creature token. If a noncreature, nonland card is milled this way, create a Blood token" (CR 701.17, 111.1):
/// the milled card is read where it went, the graveyard or wherever a replacement effect sent it, and each kind makes its one token under the ability's controller, so a land
/// creature card makes a Treasure and an Insect.
fn mill_and_make_a_token_by_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill_result(item.controller, 1).milled;
    for card in milled {
        let (land, creature) = {
            let chars = g.chars(card);
            (chars.is(CardType::Land), chars.is(CardType::Creature))
        };
        if land {
            tokens::create_a_treasure(g, item)?;
        }
        if creature {
            tokens::create(g, item.controller, &tokens::INSECT, 1)?;
        }
        if !land && !creature {
            tokens::create(g, item.controller, &tokens::BLOOD, 1)?;
        }
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_YOUR_UPKEEP,
        mill_and_make_a_token_by_type,
        "When Old Rutstein enters and at the beginning of your upkeep, mill a card. If a land card is milled this way, create a Treasure token. If a creature card is milled this way, create a 1/1 green Insect creature token. If a noncreature, nonland card is milled this way, create a Blood token.",
    )],
    ..oracle::OLD_RUTSTEIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::INSECT, &tokens::BLOOD];
