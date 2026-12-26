use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// Mode 0: "Create a 1/1 white Kor Ally creature token."
fn make_kor_ally(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KOR_ALLY_1_1_WHITE, 1)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(make_kor_ally, "Create a 1/1 white Kor Ally creature token."),
    mode(effects::creatures_you_control_get::<1, 1>, "Creatures you control get +1/+1 until end of turn."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        LANDFALL,
        &MODAL,
        "Landfall \u{2014} Whenever a land you control enters, choose one \u{2014}\n\u{2022} Create a 1/1 white Kor Ally creature token.\n\u{2022} Creatures you control get +1/+1 until end of turn.",
    )],
    ..oracle::RETREAT_TO_EMERIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::KOR_ALLY_1_1_WHITE];
