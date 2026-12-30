use cantrip_api::*;
use cantrip_oracle as oracle;

/// "This creature gets +1/+1 for each other creature named Seven Dwarves you control" (CR 613.4c, layer 7c, 201.2a): the
/// creatures of that name under this one's controller, not itself.
fn plus_one_per_other_seven_dwarves(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let state = view.state();
    let you = state.obj(source).controller;
    let n = state
        .battlefield()
        .iter()
        .filter(|&&id| {
            if id == source || state.obj(id).controller != you {
                return false;
            }
            let other = view.chars(id);
            other.is(CardType::Creature) && other.name == "Seven Dwarves"
        })
        .count() as i32;
    chars.power = chars.power.map(|v| v + n);
    chars.toughness = chars.toughness.map(|v| v + n);
}

// "A deck can have up to seven cards named Seven Dwarves" is a deck-construction rule, not an ability: the deck rules read it
// from the Oracle text.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        cantrip_mechanics::statics::itself,
        plus_one_per_other_seven_dwarves,
        "This creature gets +1/+1 for each other creature named Seven Dwarves you control.",
    )],
    ..oracle::SEVEN_DWARVES
};
