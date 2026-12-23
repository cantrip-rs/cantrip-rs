use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 2/2 green Cat creature token" (CR 111.1).
fn create_a_cat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CAT_GREEN, 1)?;
    Ok(())
}

/// "Until end of turn, creatures you control have base power and toughness X/X, where X is the number of cards in your hand"
/// (CR 613.4b, 608.2h): the hand is counted once, as this resolves.
fn creatures_you_control_have_base_pt_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.hand_of(item.controller).len() as i32;
    effects::creatures_you_control_have_base_pt(g, item, x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOU_DRAW_YOUR_SECOND_CARD,
            create_a_cat,
            "Whenever you draw your second card each turn, create a 2/2 green Cat creature token.",
        ),
        ability(
            cost("{4}{G}{G}"),
            creatures_you_control_have_base_pt_cards_in_hand,
            "{4}{G}{G}: Until end of turn, creatures you control have base power and toughness X/X, where X is the number of cards in your hand.",
        ),
    ],
    ..oracle::JOLRAEL_MWONVULI_RECLUSE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CAT_GREEN];
