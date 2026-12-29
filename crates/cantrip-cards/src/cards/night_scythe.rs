use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "When this Vehicle enters, create a 2/2 black Necron Warrior artifact creature token" (CR 603.6a, 111.1). Flying is the printed
/// keyword. Crew 2 (CR 702.122a).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            |g, item| tokens::create(g, item.controller, &tokens::NECRON_WARRIOR, 1).map(|_| ()),
            "Invasion Beams \u{2014} When this Vehicle enters, create a 2/2 black Necron Warrior artifact creature token.",
        ),
        crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    ..oracle::NIGHT_SCYTHE
};

pub static EXTRA: &[&CardDef] = &[&tokens::NECRON_WARRIOR];
