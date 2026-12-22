use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs_and_when_you_do;
use cantrip_mechanics::{damage_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Foray of Orcs deals X damage to target creature an opponent controls, where X is the amassed Army's power." (CR 608.2h, 701.47c):
/// the power as this resolves, or as it last was on the battlefield; a negative power is no damage.
fn damage_by_the_amassed_armys_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(army) = item.subject else { return Ok(()) };
    let power = targets::power_or_last_known(g, army).max(0) as u32;
    damage_target(g, item, 0, power);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], |g, item| amass_orcs_and_when_you_do::<2>(g, item, &CARD)),
    delayed: &[delayed_trigger(
        damage_by_the_amassed_armys_power,
        "When you do, Foray of Orcs deals X damage to target creature an opponent controls, where X is the amassed Army's power.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::FORAY_OF_ORCS
};
