use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "When this creature enters, you may have it deal 2 damage to another creature you control. If you do, draw a card" (CR 608.2d,
/// 120.3): the creature is no target; it is chosen as the ability resolves, choosing none being the "no". The card is drawn for
/// having done it, even if the damage was prevented or this creature has left the battlefield (the rulings, CR 118.12).
fn deal_2_to_another_creature_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = g.permanents_of(item.controller);
    let rule = select::another_creature_permanents(select::up_to(1));
    let Some(&creature) = choose::select(g, item.controller, item.object, Purpose::Choose, permanents, rule)?.first() else { return Ok(()) };
    g.damage(item.object, Target::Object(creature), 2);
    g.end_sentence();
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        deal_2_to_another_creature_then_draw,
        "When this creature enters, you may have it deal 2 damage to another creature you control. If you do, draw a card.",
    )],
    ..oracle::WICKED_GUARDIAN
};
