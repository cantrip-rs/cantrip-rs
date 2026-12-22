use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or enchanted creature deals combat damage to a player" (CR 510.2, 603.2): one or the other, whichever this
/// permanent is, a creature or an Aura attached to one.
fn this_or_enchanted_creature_deals_combat_damage_to_player(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::deals_combat_damage_to_player(q, source, event)
        .or_else(|| triggers::equipped_creature_deals_combat_damage_to_player(q, source, event))
}

/// Bestow {5}{U} (CR 702.103): as an Aura, the enchanted creature gets +3/+3 (CR 613.4c). Its damage trigger is the card's own and the
/// Aura keeps it: "Whenever this creature or enchanted creature deals combat damage to a player, draw a card."
pub static BESTOWED: CardDef = bestow::bestowed(oracle::THASSAS_EMISSARY);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::DAMAGE, this_or_enchanted_creature_deals_combat_damage_to_player),
        |g, item| effects::draw(g, item, 1),
        "Whenever this creature or enchanted creature deals combat damage to a player, draw a card.",
    )],
    statics: &[static_ability(
        Layer::PtModify,
        attach::attached_object,
        statics::plus_pt::<3, 3>,
        "Enchanted creature gets +3/+3.",
    )],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{5}{U}"),
    ..oracle::THASSAS_EMISSARY
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
