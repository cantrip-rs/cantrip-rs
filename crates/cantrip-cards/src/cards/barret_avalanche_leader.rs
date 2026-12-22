use cantrip_api::*;
use cantrip_mechanics::attach::{attach_first_target_to_second, equipment_you_control_enters};
use cantrip_mechanics::tokens::{self, REBEL};
use cantrip_mechanics::triggers::BEGINNING_OF_YOUR_COMBAT;
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// "Create a 2/2 red Rebel creature token." (CR 111.1): one, under the ability's controller.
fn create_a_rebel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &REBEL, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::ZONE_CHANGE, equipment_you_control_enters),
            create_a_rebel,
            "Avalanche! \u{2014} Whenever an Equipment you control enters, create a 2/2 red Rebel creature token.",
        ),
        // "Target Rebel you control" is a permanent of that type, a creature or not (CR 109.2, 205.3m), read through Barret's
        // words (CR 612.2); an Equipment that can't be attached to it stays where it is (CR 701.3b, 301.5c).
        triggered(
            BEGINNING_OF_YOUR_COMBAT,
            attach_first_target_to_second,
            "At the beginning of combat on your turn, attach up to one target Equipment you control to target Rebel you control.",
        )
        .targets(&[
            up_to_one(targets::EQUIPMENT_YOU_CONTROL.filter).labelled("Equipment to attach"),
            target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Rebel) }>).labelled("Rebel to attach it to"),
        ]),
    ],
    ..oracle::BARRET_AVALANCHE_LEADER
};

pub static EXTRA: &[&CardDef] = &[&REBEL];
