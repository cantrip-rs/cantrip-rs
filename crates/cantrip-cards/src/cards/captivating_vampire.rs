use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, targets, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Gain control of target creature. It becomes a Vampire in addition to its other types.": both without a duration (the
/// ruling), so both outlast the Vampire.
fn captivate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_control_of_target_and_add_type::<{ lands::sub(Subtype::Vampire) }>(g, item);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>,
        statics::plus_pt::<1, 1>,
        "Other Vampire creatures you control get +1/+1.",
    )],
    abilities: &[ability(
        tap_untapped(5, untapped_subtype_you_control::<{ lands::sub(Subtype::Vampire) }>),
        captivate,
        "Tap five untapped Vampires you control: Gain control of target creature. It becomes a Vampire in addition to its other types.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::CAPTIVATING_VAMPIRE
};
