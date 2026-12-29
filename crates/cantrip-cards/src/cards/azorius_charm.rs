use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one - Creatures you control gain lifelink until end of turn. / Draw a card. / Put target attacking or blocking
/// creature on top of its owner's library." (CR 700.2, 611.2c, 121.1, 400.3): the creature must still be attacking or blocking
/// as this resolves (CR 608.2b).
static MODAL: ModalDef = modes(&[
    mode(effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Lifelink]).0 }>, "Creatures you control gain lifelink until end of turn."),
    mode(effects::draw_a_card, "Draw a card."),
    mode(effects::put_first_target_on_top_of_library, "Put target attacking or blocking creature on top of its owner's library.")
        .targets(&[targets::ATTACKING_OR_BLOCKING_CREATURE]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::AZORIUS_CHARM };
