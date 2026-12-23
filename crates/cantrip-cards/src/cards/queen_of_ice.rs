use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// The Adventure, Rage of Winter: "Tap target creature. It doesn't untap during its controller's next untap step." (CR 701.26a, 502.3)
pub static RAGE_OF_WINTER_CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], effects::tap_and_keep_tapped),
    ..oracle::RAGE_OF_WINTER
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE,
        effects::tap_that_creature_and_it_doesnt_untap,
        "Whenever this creature deals combat damage to a creature, tap that creature. It doesn't untap during its controller's next untap step.",
    )],
    adventure: Some(&RAGE_OF_WINTER_CARD),
    ..oracle::QUEEN_OF_ICE
};

pub static EXTRA: &[&CardDef] = &[&RAGE_OF_WINTER_CARD];
