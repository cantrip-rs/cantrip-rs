use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose one —" "Cabaretti Charm deals damage equal to the number of creatures you control to target creature or
/// planeswalker." "Creatures you control get +1/+1 and gain trample until end of turn." "Create two 1/1 green and white
/// Citizen creature tokens." (CR 700.2, 608.2h): the creatures are counted as the spell resolves.
static MODAL: ModalDef = modes(&[
    mode(
        effects::damage_first_target_by_creatures_you_control,
        "Cabaretti Charm deals damage equal to the number of creatures you control to target creature or planeswalker.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER]),
    mode(
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Trample]).0 }>,
        "Creatures you control get +1/+1 and gain trample until end of turn.",
    ),
    mode(tokens::create_two_citizens, "Create two 1/1 green and white Citizen creature tokens."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CABARETTI_CHARM };

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN];
