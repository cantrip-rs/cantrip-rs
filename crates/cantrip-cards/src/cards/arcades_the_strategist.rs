use cantrip_api::*;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with defender enters" (CR 603.2, 603.6a, 702.3): a creature of yours with defender as it is
/// on entering.
fn a_creature_you_control_with_defender_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_enters(q, me, event)?;
    matches!(fired.subject, Target::Object(id) if q.chars(id).has(Keyword::Defender)).then_some(fired)
}

/// "Each creature you control with defender" (CR 702.3, 510.1a), judged as the creature is asked about.
fn creature_you_control_with_defender(q: &dyn Query, asker: &Asker, creature: ObjectId) -> bool {
    statics::creature_you_control(q, asker, creature) && q.chars(creature).has(Keyword::Defender)
}

/// Attacking "as though it didn't have defender" (CR 702.3b, 609.4) concerns only a creature with defender, so every creature
/// you control is covered; assigning damage by toughness (CR 510.1a) is for those with defender alone.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_creature_you_control_with_defender_enters),
        effects::draw_a_card,
        "Whenever a creature you control with defender enters, draw a card.",
    )],
    damage_by_toughness: &[creature_you_control_with_defender],
    attacks_despite_defender: &[statics::creature_you_control_attacks_despite_defender],
    ..oracle::ARCADES_THE_STRATEGIST
};
