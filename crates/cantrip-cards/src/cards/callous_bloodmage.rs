use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 black and green Pest creature token with 'When this token dies, you gain 1 life.'" (CR 111.1): the
/// controller of the enters trigger gets the token.
fn create_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PEST, 1)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(create_a_pest, "Create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\""),
    mode(effects::draw_a_card_and_lose_1_life, "You draw a card and you lose 1 life."),
    mode(effects::exile_first_target_players_graveyard, "Exile target player's graveyard.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n\u{2022} Create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"\n\u{2022} You draw a card and you lose 1 life.\n\u{2022} Exile target player's graveyard.",
    )],
    ..oracle::CALLOUS_BLOODMAGE
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST];
