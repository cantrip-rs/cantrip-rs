use cantrip_api::*;
use cantrip_mechanics::{attach::{enchanted_creature_cant_attack, enchanted_creature_cant_block, enchanted_permanent_cant_activate, may_attach_to_it}, targets};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls enters" (CR 603.6a): about the creature that entered, so that "that creature" is
/// the subject `may_attach_to_it` attaches this Aura to. `triggers::OPPONENTS_CREATURE_ENTERS` is about the opponent instead.
fn creature_an_opponent_controls_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield) && q.controller(*new) != me.controller && q.chars(*new).is(CardType::Creature) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, creature_an_opponent_controls_enters),
        may_attach_to_it,
        "Whenever a creature an opponent controls enters, you may attach this Aura to that creature.",
    )],
    attack_rules: &[enchanted_creature_cant_attack],
    block_rules: &[enchanted_creature_cant_block],
    activation_rules: &[enchanted_permanent_cant_activate],
    ..oracle::PRISON_TERM
};
