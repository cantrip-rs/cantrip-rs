use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever an attacking creature you control or a blocking creature an opponent controls dies" (CR 700.4, 508.1k, 509.1g, 603.10a): the
/// creature as it last was on the battlefield, this one included while it attacks.
fn your_attacker_or_their_blocker_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.was_blocking(*old) => triggers::creature_an_opponent_controls_dies(q, me, event),
        _ => triggers::attacking_creature_you_control_dies(q, me, event),
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, your_attacker_or_their_blocker_dies),
            tokens::create_zombies::<1>,
            "Negative Energy Cone \u{2014} Whenever an attacking creature you control or a blocking creature an opponent controls dies, create a 2/2 black Zombie creature token.",
        ),
        ability(
            cost("{5}{B}"),
            effects::return_this_card_to_battlefield_tapped,
            "{5}{B}: Return this card from your graveyard to the battlefield tapped.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::DEATH_TYRANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
