use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Choose one —" "Put target creature on top of its owner's library." "Jeskai Charm deals 4 damage to target opponent or
/// planeswalker." "Creatures you control get +1/+1 and gain lifelink until end of turn." (CR 700.2)
static MODAL: ModalDef = modes(&[
    mode(effects::put_first_target_on_top_of_library, "Put target creature on top of its owner's library.").targets(&[targets::CREATURE]),
    mode(effects::damage_first_target::<4>, "Jeskai Charm deals 4 damage to target opponent or planeswalker.")
        .targets(&[targets::OPPONENT_OR_PLANESWALKER]),
    mode(
        effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Lifelink]).0 }>,
        "Creatures you control get +1/+1 and gain lifelink until end of turn.",
    ),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::JESKAI_CHARM };
