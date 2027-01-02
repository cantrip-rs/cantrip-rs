use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, effects, lands, library, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another Insect you control dies" (CR 700.4, 603.10a), the ability about the permanent that died.
fn another_insect_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { old, .. } = event else { return None };
    triggers::another_of_subtype_you_control_dies::<{ lands::sub(Subtype::Insect) }>(q, me, event)?;
    Fired::about(Target::Object(*old))
}

/// "Put it on the bottom of its owner's library, then mill two cards." (CR 400.7e, 701.17a): two instructions, and you mill
/// whether or not there was a card to move.
fn bottom_then_mill_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(died) = item.subject else { return Ok(()) };
    library::put_what_it_became_into_library(g, item.object, died, LibraryPlace::Bottom)?;
    g.end_sentence();
    g.mill(item.controller, 2);
    Ok(())
}

/// "Target Insect": any permanent with the type, a creature or not (CR 109.2).
fn insect(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::permanent_of_any_subtype(q, asker, t, &[Subtype::Insect])
}

fn pump_and_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::target_creature_gets_and_gains_all(g, item, 1, 0, &[Keyword::Deathtouch])
}

pub static CARD: CardDef = CardDef {
    play_rules: &[PlayRule::LandsFromGraveyard],
    granted_ways: &[GrantedWay {
        text: "You may play lands and cast Insect spells from your graveyard.",
        cost: cast_from_your_graveyard::card_of_subtype::<{ lands::sub(Subtype::Insect) }>,
        permission: true,
        ..GrantedWay::CAST
    }],
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_insect_you_control_dies),
            bottom_then_mill_two,
            "Whenever another Insect you control dies, put it on the bottom of its owner's library, then mill two cards.",
        ),
        ability(cost("{1}{B/G}"), pump_and_deathtouch, "{1}{B/G}: Target Insect gets +1/+0 and gains deathtouch until end of turn.")
            .targets(&[target(insect)]),
    ],
    ..oracle::ZASK_SKITTERING_SWARMLORD
};
