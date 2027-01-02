use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(
        effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>,
        "Pray for Protection \u{2014} Creatures you control gain indestructible until end of turn.",
    ),
    mode(effects::you_and_first_target_player_each_draw::<2>, "Strike a Deal \u{2014} You and target opponent each draw two cards.")
        .targets(&[targets::OPPONENT]),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::YOUR_TEMPLE_IS_UNDER_ATTACK
};
