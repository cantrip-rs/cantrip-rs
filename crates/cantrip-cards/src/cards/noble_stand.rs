use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// `Event::Blocks` comes once per blocker and attacker pair, with `declared` true only on the first pair of each blocker, so a
/// blocker blocking several attackers triggers once.
fn creature_you_control_blocks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Blocks { blocker, declared: true, .. } if q.controller(*blocker) == me.controller => Fired::PLAIN,
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, creature_you_control_blocks),
        |g, item| effects::gain_life(g, item, 2),
        "Whenever a creature you control blocks, you gain 2 life.",
    )],
    ..oracle::NOBLE_STAND
};
