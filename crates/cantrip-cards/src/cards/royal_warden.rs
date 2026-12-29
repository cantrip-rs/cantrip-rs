use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers, unearth};
use cantrip_oracle as oracle;

/// "When this creature enters, create two tapped 2/2 black Necron Warrior artifact creature tokens" (CR 603.6a, 111.1, 111.4):
/// both enter tapped, under the ability's controller.
fn create_two_tapped_necron_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::NECRON_WARRIOR, 2)?;
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::NECRON_WARRIOR];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_two_tapped_necron_warriors,
            "When this creature enters, create two tapped 2/2 black Necron Warrior artifact creature tokens.",
        ),
        unearth::ability(mana("{3}{B}"), "Unearth {3}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::ROYAL_WARDEN
};
