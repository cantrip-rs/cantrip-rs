use cantrip_api::*;
use cantrip_mechanics::{combat, lands, tokens, triggers, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Whenever you attack, you create a Food token for each player being attacked" (CR 508.1m, 111.10b): counted as the ability
/// resolves, each player once however many creatures attack them, and one event (CR 111.1).
fn a_food_for_each_player_being_attacked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = combat::players_being_attacked(g);
    tokens::create(g, item.controller, &tokens::FOOD, count)?;
    Ok(())
}

/// "Create X 1/1 white Human creature tokens": X is the number of Foods tapped to pay the cost, announced as the ability is
/// activated (CR 107.3a, 601.2b, 602.2b), and the tokens are made together (CR 111.1).
fn create_x_human_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::HUMAN, item.x)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_ATTACK,
            a_food_for_each_player_being_attacked,
            "Whenever you attack, you create a Food token for each player being attacked. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
        ability(
            cost("{W}, {T}").and(tap_x_untapped(untapped_subtype_you_control::<{ lands::sub(Subtype::Food) }>)),
            create_x_human_tokens,
            "{W}, {T}, Tap X untapped Foods you control: Create X 1/1 white Human creature tokens.",
        ),
    ],
    ..oracle::APOTHECARY_WHITE
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD, &tokens::HUMAN];
