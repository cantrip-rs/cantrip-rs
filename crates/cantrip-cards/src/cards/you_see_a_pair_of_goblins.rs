use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Choose one —" "Charge Them — Creatures you control get +2/+0 until end of turn." "Befriend Them — Create two 1/1 red
/// Goblin creature tokens." (CR 700.2; the flavor words are CR 207.2d).
static MODAL: ModalDef = modes(&[
    mode(effects::creatures_you_control_get::<2, 0>, "Charge Them \u{2014} Creatures you control get +2/+0 until end of turn."),
    mode(tokens::create_goblins::<2>, "Befriend Them \u{2014} Create two 1/1 red Goblin creature tokens."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YOU_SEE_A_PAIR_OF_GOBLINS };

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
