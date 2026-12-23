use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another creature you control dies, it deals damage": the creature that died is what the trigger is about, so it, not
/// this creature, deals the damage, with the power it last had on the battlefield (CR 603.10a, 608.2h).
fn another_creature_you_control_dies_which(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::another_creature_you_control_dies(q, me, event).and(Fired::about(Target::Object(*old)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_dies_which),
        effects::that_creature_deals_damage_equal_to_its_power_to_first_target,
        "Whenever another creature you control dies, it deals damage equal to its power to target player or planeswalker.",
    )
    .targets(&[targets::PLAYER_OR_PLANESWALKER])],
    ..oracle::STALKING_VENGEANCE
};
