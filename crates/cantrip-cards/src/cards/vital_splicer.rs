use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{lands, regenerate, targets, tokens};
use cantrip_oracle as oracle;

/// "When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token." (CR 111.1).
fn create_a_phyrexian_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PHYREXIAN_GOLEM, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_a_phyrexian_golem, "When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token."),
        // "Target Golem" is any permanent with that type, a creature or not (CR 109.2).
        ability(cost("{1}"), regenerate::target_effect, "{1}: Regenerate target Golem you control.")
            .targets(&[target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Golem) }>)]),
    ],
    ..oracle::VITAL_SPLICER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_GOLEM];
