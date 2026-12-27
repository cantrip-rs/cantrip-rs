use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers::artifact_creature_you_control_deals_combat_damage_to_player};
use cantrip_oracle as oracle;

/// Creates the tapped 3/3 Robot token that the energy payment buys.
fn create_robot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::ROBOT_3_3, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, artifact_creature_you_control_deals_combat_damage_to_player),
            effects::you_get_energy::<1>,
            "Whenever one or more artifact creatures you control deal combat damage to a player, you get {E} (an energy counter).",
        )
        .sums_per_subject(),
        ability(
            Cost::pay_energy(3),
            create_robot,
            "Pay {E}{E}{E}: Create a tapped 3/3 colorless Robot artifact creature token.",
        ),
    ],
    ..oracle::AUTOMATED_ASSEMBLY_LINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::ROBOT_3_3];
