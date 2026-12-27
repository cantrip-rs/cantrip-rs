use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another legendary creature you control enters" (CR 603.6a): the legendary creature entering under your control
/// (`triggers::legendary_creature_you_control_enters`), but not Gimli itself, which is legendary too.
fn another_legendary_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, .. } if *new != me.source => triggers::legendary_creature_you_control_enters(q, me, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_legendary_creature_you_control_enters),
            effects::plus_one_counter_on_this,
            "Whenever another legendary creature you control enters, put a +1/+1 counter on Gimli.",
        ),
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            tokens::create_a_treasure,
            "Whenever Gimli deals combat damage to a player, create a Treasure token.",
        ),
    ],
    ..oracle::GIMLI_OF_THE_GLITTERING_CAVES
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
