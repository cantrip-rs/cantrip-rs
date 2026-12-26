use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT;
use cantrip_mechanics::{double, effects, targets};
use cantrip_oracle as oracle;

/// "Target creature you control gains double strike until end of turn." (CR 702.4).
pub static SWEEPING_CLEAVE: CardDef = CardDef {
    spell: spell(&[targets::CREATURE_YOU_CONTROL], effects::target_gains_double_strike),
    ..oracle::SWEEPING_CLEAVE
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_CREATURE_ATTACKS_SUBJECT,
            double::its_power,
            "Whenever equipped creature attacks, double its power until end of turn.",
        ),
        equip(mana("{1}{R}"), "Equip {1}{R}"),
    ],
    adventure: Some(&SWEEPING_CLEAVE),
    ..oracle::TWO_HANDED_AXE
};

pub static EXTRA: &[&CardDef] = &[&SWEEPING_CLEAVE];
