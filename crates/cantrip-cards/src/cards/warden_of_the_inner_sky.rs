use cantrip_api::*;
use cantrip_mechanics::{card_types, effects, untapped_you_control};
use cantrip_oracle as oracle;

/// "As long as this creature has three or more counters on it" (CR 122.1): counters of any kind, added up.
fn has_three_or_more_counters(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected && q.state().obj(source).counters_in_all() >= 3
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        tap_untapped(3, untapped_you_control::<{ card_types(&[CardType::Artifact, CardType::Creature]) }>),
        effects::plus_one_counter_on_this_and_scry::<1>,
        "Tap three untapped artifacts and/or creatures you control: Put a +1/+1 counter on this creature. Scry 1. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    statics: &[static_ability(
        Layer::Ability,
        has_three_or_more_counters,
        cantrip_mechanics::statics::have_flying_and_vigilance,
        "As long as this creature has three or more counters on it, it has flying and vigilance.",
    )],
    ..oracle::WARDEN_OF_THE_INNER_SKY
};
