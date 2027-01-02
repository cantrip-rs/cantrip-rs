use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one" (CR 700.2): Fight the Current returns a nonland permanent to its owner's hand (CR 400.3), Find a Crossing is a
/// +1/+0 and "can't be blocked this turn" (CR 611.2a), which changes no block already made (CR 509.1h).
static MODAL: ModalDef = modes(&[
    mode(effects::return_first_target_to_hand, "Fight the Current \u{2014} Return target nonland permanent to its owner's hand.")
        .targets(&[targets::NONLAND_PERMANENT]),
    mode(
        effects::target_creature_gets_and_cant_be_blocked_this_turn::<1, 0>,
        "Find a Crossing \u{2014} Target creature gets +1/+0 until end of turn and can't be blocked this turn.",
    )
    .targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YOU_COME_TO_A_RIVER };
