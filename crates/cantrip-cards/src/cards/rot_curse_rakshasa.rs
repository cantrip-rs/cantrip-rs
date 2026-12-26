use cantrip_api::*;
use cantrip_mechanics::{counters, targets};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // Trample and decayed are core keywords (CR 702.19, 702.147a), read from the card's JSON. Renew is an ability word
    // (CR 207.2c); X target creatures: the slot is counted by the X announced, and asked once it is (CR 601.2b-c).
    abilities: &[ability(cost("{X}{B}{B}").and(EXILE_THIS), counters::one_on_each_target::<{ CounterKind::Decayed as usize }>, "Renew \u{2014} {X}{B}{B}, Exile this card from your graveyard: Put a decayed counter on each of X target creatures. Activate only as a sorcery.")
        .from(ZoneKind::Graveyard)
        .sorcery_speed()
        .targets(&[targets::CREATURE.counted()])],
    ..oracle::ROT_CURSE_RAKSHASA
};
