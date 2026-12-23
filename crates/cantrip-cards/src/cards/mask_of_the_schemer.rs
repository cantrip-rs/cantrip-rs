use cantrip_api::*;
use cantrip_mechanics::attach::equip;
use cantrip_mechanics::{connive_n, triggers};
use cantrip_oracle as oracle;

/// "Whenever equipped creature deals combat damage to a player" (CR 510.2, 603.2), with the creature that dealt it as the subject:
/// "it" is still that creature if the Mask has moved or left by the time this resolves.
fn equipped_creature_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::equipped_creature_deals_combat_damage_to_player(q, source, event)?;
    let Event::Damage { source: dealer, .. } = *event else { return None };
    Fired::about(Target::Object(dealer))
}

/// "It connives X, where X is the amount of damage it dealt to that player" (CR 701.50d): the damage the trigger carried from its
/// event. The creature connives even if it has left the battlefield (CR 701.50b), and its controller draws and discards.
fn it_connives_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    connive_n(g, creature, item.object, item.matched_damage_amount())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::DAMAGE, equipped_creature_deals_combat_damage_to_player),
            it_connives_that_much,
            "Whenever equipped creature deals combat damage to a player, it connives X, where X is the amount of damage it dealt to that player. (Draw X cards, then discard X cards. Put a +1/+1 counter on that creature for each nonland card discarded this way.)",
        )
        .damage_amount(),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::MASK_OF_THE_SCHEMER
};
