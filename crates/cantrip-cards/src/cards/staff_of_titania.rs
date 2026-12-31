use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever equipped creature attacks, create a 1/1 green Forest Dryad land creature token." (CR 111.1, 305.6).
fn create_a_dryad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOREST_DRYAD, 1)?;
    Ok(())
}

/// "Equipped creature gets +X/+X, where X is the number of Forests you control." (CR 613.4c): the Equipment's controller's
/// Forests, counted continuously.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        attached_object,
        lands::plus_per_subtype_you_control::<{ lands::sub(Subtype::Forest) }, false, 1, 1>,
        "Equipped creature gets +X/+X, where X is the number of Forests you control.",
    )],
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS,
            create_a_dryad,
            "Whenever equipped creature attacks, create a 1/1 green Forest Dryad land creature token.",
        ),
        equip(mana("{3}"), "Equip {3}"),
    ],
    ..oracle::STAFF_OF_TITANIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOREST_DRYAD];
