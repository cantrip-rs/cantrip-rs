use cantrip_api::*;
use cantrip_mechanics::{effects, lands, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken Soldier you control dies" (CR 700.4, 603.10a, 111.7): looked back on, so a Soldier that dies at the
/// same time as this one counts (the ruling). The word Soldier is read through this card's text (CR 612.2).
fn another_nontoken_soldier_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::ZoneChange { old, .. } if old != me.source && !q.obj(old).token => {
            triggers::of_subtype_you_control_dies::<{ lands::sub(Subtype::Soldier) }>(q, me, event)
        }
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::plus_one_counter_on_target,
            "At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.",
        )
        .targets(&[targets::CREATURE_YOU_CONTROL]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_nontoken_soldier_you_control_dies),
            tokens::create_a_soldier_artifact,
            "Whenever another nontoken Soldier you control dies, create a 1/1 colorless Soldier artifact creature token.",
        ),
    ],
    ..oracle::SIEGE_VETERAN
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER_ARTIFACT];
