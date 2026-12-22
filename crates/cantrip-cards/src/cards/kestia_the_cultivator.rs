use cantrip_api::*;
use cantrip_mechanics::{attach, bestow, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever an enchanted creature or enchantment creature you control attacks" (CR 508.1m, 603.2c): "you control" is of both (the
/// ruling), one trigger for each attacking creature, and one only for a creature that is both.
fn enchanted_or_enchantment_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if targets::is_enchanted(q, *attacker) || q.chars(*attacker).is(CardType::Enchantment) => {
            triggers::creature_you_control_attacks(q, me, event)
        }
        _ => None,
    }
}

/// Bestow {3}{G}{W}{U} (CR 702.103): as an Aura, the enchanted creature gets +4/+4 (CR 613.4c).
pub static BESTOWED: CardDef = bestow::bestowed(oracle::KESTIA_THE_CULTIVATOR);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKS, enchanted_or_enchantment_creature_you_control_attacks),
        |g, item| effects::draw(g, item, 1),
        "Whenever an enchanted creature or enchantment creature you control attacks, draw a card.",
    )],
    statics: &[static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<4, 4>, "Enchanted creature gets +4/+4.")],
    bestow: Some(&BESTOWED),
    bestow_cost: mana("{3}{G}{W}{U}"),
    ..oracle::KESTIA_THE_CULTIVATOR
};

pub static EXTRA: &[&CardDef] = &[&BESTOWED];
