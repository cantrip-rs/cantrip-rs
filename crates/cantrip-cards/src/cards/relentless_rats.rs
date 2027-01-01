use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each other creature on the battlefield named Relentless Rats." (CR 613.4c, layer 7c, 201.2a):
/// anyone's, not itself. A name is no word a text change reaches (CR 612.2).
fn plus_one_per_other_relentless_rats(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let others = view
        .state()
        .battlefield()
        .iter()
        .filter(|&&id| {
            if id == source {
                return false;
            }
            let other = view.chars(id);
            other.is(CardType::Creature) && other.is_named("Relentless Rats")
        })
        .count() as i32;
    chars.power = chars.power.map(|v| v + others);
    chars.toughness = chars.toughness.map(|v| v + others);
}

// "A deck can have any number of cards named Relentless Rats" is a deck-construction rule (CR 100.2a), not an ability: the deck
// rules read it from the Oracle text.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::itself,
        plus_one_per_other_relentless_rats,
        "This creature gets +1/+1 for each other creature on the battlefield named Relentless Rats.",
    )],
    ..oracle::RELENTLESS_RATS
};
