use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, choose one -" (CR 603.6a, 700.2b). The mode labels are not creature types.
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<2, 2>, "Bardic Inspiration \u{2014} Target creature gets +2/+2 until end of turn.")
        .targets(&[targets::CREATURE]),
    mode(effects::gain_life_amount::<3>, "Song of Rest \u{2014} You gain 3 life."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        THIS_ENTERS,
        &MODAL,
        "When this creature enters, choose one \u{2014}\n• Bardic Inspiration \u{2014} Target creature gets +2/+2 until end of turn.\n• Song of Rest \u{2014} You gain 3 life.",
    )],
    ..oracle::INSPIRING_BARD
};
