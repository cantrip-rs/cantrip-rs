use cantrip_api::*;
use cantrip_mechanics::attach::{equip, equip_quality};
use cantrip_mechanics::{fight, lands, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever equipped creature attacks, it deals damage equal to its power to target creature defending player controls" (CR
/// 120.3, 508.5). The equipped creature is the damage's source, so its keywords count; the amount is its power as this resolves.
/// The trigger is the Blade's own, controlled by its controller, and the creature is its subject (`EQUIPPED_CREATURE_ATTACKS_SUBJECT`).
fn it_deals_its_power_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let Some(victim) = targets::object(g, item, 0) else { return Ok(()) };
    fight::bite(g, creature, victim);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_SUBJECT,
            it_deals_its_power_to_target,
            "Whenever equipped creature attacks, it deals damage equal to its power to target creature defending player controls.",
        )
        .targets(&[targets::CREATURE_DEFENDING_PLAYER_CONTROLS]),
        equip_quality(mana("{2}"), &[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Elf) }>)], "Equip Elf {2}"),
        equip(mana("{5}"), "Equip {5}"),
    ],
    ..oracle::LOTHL_RIEN_BLADE
};
