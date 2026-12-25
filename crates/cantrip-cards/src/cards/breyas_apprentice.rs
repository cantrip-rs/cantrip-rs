use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, tokens, triggers};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(
        library::exile_top_card_play_until_end_of_next_turn,
        "Exile the top card of your library. Until the end of your next turn, you may play that card.",
    ),
    mode(effects::target_creature_gets::<2, 0>, "Target creature gets +2/+0 until end of turn.").targets(&[targets::CREATURE]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_a_thopter,
            "When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.",
        ),
        modal_ability(
            TAP.and(sacrifice(1, targets::filters::artifact)),
            &MODAL,
            "{T}, Sacrifice an artifact: Choose one —\n• Exile the top card of your library. Until the end of your next turn, you may play that card.\n• Target creature gets +2/+0 until end of turn.",
        ),
    ],
    ..oracle::BREYAS_APPRENTICE
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
