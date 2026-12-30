use cantrip_api::*;
use cantrip_mechanics::{effects, lands, pump, triggers};
use cantrip_oracle as oracle;

/// "Celeborn gets +1/+1 until end of turn for each card looked at while scrying this way." (CR 611.2a, 701.22): the number is the
/// scry's own count of cards looked at (`triggers::you_scry_looking_at`), fixed as the ability triggers, so a scry of an empty
/// library gives +0/+0 (CR 701.22d).
fn pump_by_cards_looked_at(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = item.data[0] as i32;
    pump(g, item.object, item.object, n, n);
    Ok(())
}

/// "Whenever you attack with one or more Elves, scry 1." (CR 508.1m, 603.2c): one trigger per combat however many Elves attack.
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Elf) }>),
            |g, item| effects::scry(g, item, 1),
            "Whenever you attack with one or more Elves, scry 1.",
        )
        .once_per_batch(),
        triggered(
            when_asked(EventMask::SCRIED, triggers::you_scry_looking_at),
            pump_by_cards_looked_at,
            "Whenever you scry, Celeborn gets +1/+1 until end of turn for each card looked at while scrying this way.",
        ),
    ],
    ..oracle::CELEBORN_THE_WISE
};
