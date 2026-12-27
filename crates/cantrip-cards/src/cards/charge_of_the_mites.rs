use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose one —" "Charge of the Mites deals damage equal to the number of creatures you control to target creature or
/// planeswalker." "Create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and 'This token can't block.'"
/// (CR 700.2).
static MODAL: ModalDef = modes(&[
    mode(
        effects::damage_first_target_by_creatures_you_control,
        "Charge of the Mites deals damage equal to the number of creatures you control to target creature or planeswalker.",
    )
    .targets(&[targets::CREATURE_OR_PLANESWALKER]),
    mode(
        tokens::create_phyrexian_mites::<2>,
        "Create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\" (Players dealt combat damage by them also get a poison counter.)",
    ),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::CHARGE_OF_THE_MITES };

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
