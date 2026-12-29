use cantrip_api::*;
use cantrip_mechanics::{devotion, targets};
use cantrip_oracle as oracle;

/// "Tymaret's toughness is equal to your devotion to black" (CR 604.3, 700.5, layer 7a): a characteristic-defining ability counting
/// the {B} in the mana costs of permanents its controller controls, the color word read through the words of Tymaret's text (CR 612).
fn toughness_is_devotion_to_black(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let black = ColorSet::of(q.words(source).color(Color::Black));
    chars.toughness = Some(devotion::devotion_in_layers(q, q.controller(source), black) as i32);
}

/// "Exile up to two target cards from graveyards. You gain 1 life for each creature card exiled this way." (CR 115.1, 608.2b): the
/// targets still in their graveyards are exiled together, from any graveyards; the life counts the creature cards among them.
fn exile_and_gain_life_per_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exile_all(&targets::legal_objects(g, item));
    g.end_sentence();
    let creatures = exiled.iter().filter(|&&card| g.chars(card).is(CardType::Creature)).count();
    g.gain_life(item.controller, creatures as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        toughness_is_devotion_to_black,
        "Tymaret's toughness is equal to your devotion to black.",
    )
    .lost_pt(2, 0)],
    abilities: &[ability(cost("{1}{B}"), exile_and_gain_life_per_creature, "{1}{B}: Exile up to two target cards from graveyards. You gain 1 life for each creature card exiled this way.")
        .targets(&[targets::CARD_IN_A_GRAVEYARD.between(0, 2)])],
    ..oracle::TYMARET_CHOSEN_FROM_DEATH
};
