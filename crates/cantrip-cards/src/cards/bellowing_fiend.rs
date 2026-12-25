use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "This creature deals 3 damage to that creature's controller and 3 damage to you" (CR 120.2, 608.2h): that creature's controller as
/// the ability resolves, or as it last existed on the battlefield. Both are dealt at once, 6 to you when the creature was your own.
fn three_to_its_controller_and_three_to_you(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let controller = g.controller(creature);
    g.damage_together(&[(item.object, Target::Player(controller), 3), (item.object, Target::Player(item.controller), 3)]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::this_deals_damage_to_a_creature),
        three_to_its_controller_and_three_to_you,
        "Whenever this creature deals damage to a creature, this creature deals 3 damage to that creature's controller and 3 damage to you.",
    )],
    ..oracle::BELLOWING_FIEND
};
