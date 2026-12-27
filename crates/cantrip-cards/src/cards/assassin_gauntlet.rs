use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{grant_delayed_ability, plus_pt};
use cantrip_mechanics::{effects, targets, triggers::{self, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "When this Equipment enters, attach it to up to one target creature you control. Tap all creatures target opponent
/// controls" (CR 603.1, 701.3a, 701.26a, 115.1, 608.2b): the creature chosen, if one was, gets the Equipment (an Equipment
/// attaches only to a creature, CR 701.3a); the opponent's creatures are tapped together if that player is still a legal
/// target. Each part does nothing on its own when its target was never chosen or has become illegal.
fn attach_then_tap_opponents_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        g.attach(item.object, creature);
    }
    g.end_sentence();
    let Some(player) = targets::player(g, item, 1) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.tap_together(&creatures);
    Ok(())
}

/// Equipment: the equipped creature gets +1/+1 and has the granted combat-damage trigger, which draws then discards
/// (CR 613.1f, 613.4c, 121.1, 701.9); Equip {2} (CR 702.6a, 601.2h).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            attach_then_tap_opponents_creatures,
            "When this Equipment enters, attach it to up to one target creature you control. Tap all creatures target opponent controls.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL.optional(), targets::OPPONENT]),
        equip(mana("{2}"), "Equip {2}"),
    ],
    delayed: &[triggered(
        triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_SUBJECT,
        effects::draw_then_discard::<1, 1>,
        "Whenever this creature deals combat damage to a player, draw a card, then discard a card.",
    )],
    statics: &[
        static_ability(Layer::Ability, attached_object, grant_delayed_ability, "Equipped creature gets +1/+1 and has \"Whenever this creature deals combat damage to a player, draw a card, then discard a card.\""),
        static_ability(Layer::PtModify, attached_object, plus_pt::<1, 1>, "Equipped creature gets +1/+1 and has \"Whenever this creature deals combat damage to a player, draw a card, then discard a card.\"").continues(),
    ],
    ..oracle::ASSASSIN_GAUNTLET
};
