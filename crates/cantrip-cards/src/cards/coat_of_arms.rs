use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Each creature gets +1/+1 for each other creature on the battlefield that shares at least one creature type with it"
/// (CR 613.4c, layer 7c; CR 205.3m): every creature, whoever controls it, gets its own count - the other creatures, any
/// player's, with a creature type in common with it, as the type-changing layers left them (read through the view as the
/// layer stands). A creature counts once however many types it shares (the 2009-10-01 ruling); a changeling shares with
/// every creature that has a creature type, and a creature with none shares with nothing.
fn plus_one_per_other_creature_sharing_a_type(q: &dyn LayerQuery, _: ObjectId, creature: ObjectId, chars: &mut Chars) {
    let mine = q.chars(creature).subtypes;
    let state = q.state();
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| {
            let other = q.chars(id);
            id != creature && other.is(CardType::Creature) && statics::shares_creature_type(mine, other.subtypes)
        })
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability_for_each(
        Layer::PtModify,
        statics::all_creatures,
        plus_one_per_other_creature_sharing_a_type,
        "Each creature gets +1/+1 for each other creature on the battlefield that shares at least one creature type with it.",
    )],
    ..oracle::COAT_OF_ARMS
};
