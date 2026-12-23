use cantrip_api::*;
use cantrip_mechanics::{fight, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature with flying attacks you or a planeswalker you control" (CR 508.1, 603.2): the flying is checked as the attack
/// is declared (`has_flying_creature` of the attacker as it is then), and the attacker is then the trigger's object.
fn flying_creature_attacks_you_or_a_planeswalker_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = event else { return None };
    if !targets::has_flying_creature(q, *attacker) {
        return None;
    }
    triggers::creature_attacks_you_or_a_planeswalker_you_control(q, me, event)
}

/// "this creature deals damage equal to its power to that creature" (CR 120.3, 608.2h): this creature's power as the trigger resolves
/// (CR 113.7a if it has left), the creature that attacked being the object the trigger is about.
fn this_deals_damage_equal_to_its_power_to_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    fight::bite(g, item.object, attacker);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, flying_creature_attacks_you_or_a_planeswalker_you_control),
        this_deals_damage_equal_to_its_power_to_that_creature,
        "Whenever a creature with flying attacks you or a planeswalker you control, this creature deals damage equal to its power to that creature.",
    )],
    ..oracle::PALAZZO_ARCHERS
};
