use cantrip_api::*;
use cantrip_mechanics::{effects, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Incubate 2 twice" (CR 701.53a): two Incubator tokens, each with two +1/+1 counters, under the ability's controller.
fn incubate_two_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::incubate(g, item.controller, 2)?;
    tokens::incubate(g, item.controller, 2)
}

static MODAL: ModalDef = modes(&[
    mode(incubate_two_twice, "Incubate 2 twice."),
    mode(tokens::transform_all_incubators_you_control, "Transform all Incubator tokens you control."),
    mode(
        effects::of_subtype_you_control_gain_until_end_of_turn::<{ lands::sub(Subtype::Phyrexian) }, { Keywords::of(&[Keyword::FirstStrike, Keyword::Deathtouch]).0 }>,
        "Phyrexians you control gain first strike and deathtouch until end of turn.",
    ),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        &MODAL,
        "At the beginning of combat on your turn, choose one \u{2014}\n\u{2022} Incubate 2 twice. (To incubate 2, create an Incubator token with two +1/+1 counters on it and \"{2}: Transform this token.\" It transforms into a 0/0 Phyrexian artifact creature.)\n\u{2022} Transform all Incubator tokens you control.\n\u{2022} Phyrexians you control gain first strike and deathtouch until end of turn.",
    )],
    ..oracle::GLISSA_HERALD_OF_PREDATION
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
