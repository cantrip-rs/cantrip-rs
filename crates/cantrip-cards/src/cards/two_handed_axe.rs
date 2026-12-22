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

/// "Double its power until end of turn." (CR 701.10a): the creature that attacked gets +X/+0 for the power it has as the ability
/// resolves, whether or not this Equipment is still attached to it.
fn double_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    double::power(g, item.object, creature);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_CREATURE_ATTACKS_SUBJECT,
            double_its_power,
            "Whenever equipped creature attacks, double its power until end of turn.",
        ),
        equip(mana("{1}{R}"), "Equip {1}{R}"),
    ],
    adventure: Some(&SWEEPING_CLEAVE),
    ..oracle::TWO_HANDED_AXE
};

pub static EXTRA: &[&CardDef] = &[&SWEEPING_CLEAVE];
