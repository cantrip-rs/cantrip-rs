use cantrip_api::*;
use cantrip_mechanics::{targets, tokens};
use cantrip_oracle as oracle;

/// I: "You and target opponent each create a Food token." (CR 111.1, 111.10b): one instruction, so both Foods are made together.
/// With the opponent an illegal target the chapter does nothing, for you either (CR 608.2b).
fn you_and_target_opponent_make_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let food = g.card_id(&tokens::FOOD);
    g.create_tokens_together(&[(food, item.controller), (food, opponent)])?;
    Ok(())
}

/// II: "Each opponent loses 3 life. Create a Treasure token." (CR 119.3, 111.10a).
fn each_opponent_loses_3_life_and_you_get_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 3);
    g.end_sentence();
    tokens::create_treasure(g, item.controller)
}

/// III: "Create three tapped 1/1 white Spirit creature tokens with flying." (CR 111.1, 111.4): the three are made together, tapped.
fn create_three_tapped_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 3).map(|_| ())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, you_and_target_opponent_make_food, "I \u{2014} You and target opponent each create a Food token.")
            .targets(&[targets::OPPONENT]),
        chapter(2, each_opponent_loses_3_life_and_you_get_a_treasure, "II \u{2014} Each opponent loses 3 life. Create a Treasure token."),
        chapter(3, create_three_tapped_spirits, "III \u{2014} Create three tapped 1/1 white Spirit creature tokens with flying."),
    ],
    ..oracle::OATH_OF_THE_GREY_HOST
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
