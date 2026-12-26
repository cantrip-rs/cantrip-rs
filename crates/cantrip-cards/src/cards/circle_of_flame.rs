use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature without flying attacks you or a planeswalker you control" (CR 508.1, 603.2): the flying is checked as the
/// attack is declared (`has_flying_creature` of the attacker as it is then), and the attacker is then the trigger's object.
fn creature_without_flying_attacks_you_or_a_planeswalker_you_control(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Attacks { attacker, .. } = event else { return None };
    if targets::has_flying_creature(q, *attacker) {
        return None;
    }
    triggers::creature_attacks_you_or_a_planeswalker_you_control(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, creature_without_flying_attacks_you_or_a_planeswalker_you_control),
        effects::damage_that_creature::<1>,
        "Whenever a creature without flying attacks you or a planeswalker you control, this enchantment deals 1 damage to that creature.",
    )],
    ..oracle::CIRCLE_OF_FLAME
};
