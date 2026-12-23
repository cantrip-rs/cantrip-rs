use cantrip_api::*;
use cantrip_mechanics::{attach, effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever one or more creatures that are enchanted by an Aura you control attack" (CR 508.1m, 603.2): one declaration of
/// attackers in which some creature is enchanted by an Aura this creature's controller controls. The attacking creature may be
/// anyone's, and the declaration triggers once however many such creatures it has.
fn enchanted_by_aura_you_control_attack(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::AttackersDeclared { .. }
            if q.state().battlefield().iter().any(|&c| q.is_attacking(c) && attach::enchanted_by_an_aura_you_control(q, me.controller, c)) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

const ENCHANTED_CREATURE_ATTACKS: Trigger = when_asked(EventMask::ATTACKERS_DECLARED, enchanted_by_aura_you_control_attack);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::ENCHANTMENT_YOU_CONTROL_ENTERS,
            goad::tap_and_goad_targets,
            "Whenever an enchantment you control enters, tap up to one target creature and goad it.",
        )
        .targets(&[targets::CREATURE.optional()]),
        triggered(
            ENCHANTED_CREATURE_ATTACKS,
            |g, item| effects::draw(g, item, 1),
            "Whenever one or more creatures that are enchanted by an Aura you control attack, draw a card.",
        ),
    ],
    ..oracle::KILLIAN_DECISIVE_MENTOR
};
