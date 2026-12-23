use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may tap any number of untapped creatures you control. You gain 2 life for each creature tapped
/// this way." (CR 701.26a, 119.3, 608.2d): the creatures are chosen as the ability resolves, from the untapped creatures its
/// controller controls at that time, this creature included (it needs no {T} to be tapped by an effect), and tapped together.
/// The life is for the creatures that really became tapped.
fn may_tap_any_number_of_creatures_gain_two_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let untapped: Vec<ObjectId> =
        g.permanents_of(you).into_iter().filter(|&id| !g.state().obj(id).tapped && g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Tap, untapped.clone(), Selection::listed(select::ANY_NUMBER, &untapped, untapped.clone()))?;
    if chosen.is_empty() {
        return Ok(());
    }
    g.tap_together(&chosen);
    g.end_sentence();
    let tapped = chosen.iter().filter(|&&id| g.state().obj(id).tapped).count() as i32;
    effects::gain_life(g, item, 2 * tapped)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_tap_any_number_of_creatures_gain_two_each,
        "When this creature enters, you may tap any number of untapped creatures you control. You gain 2 life for each creature tapped this way.",
    )],
    ..oracle::JADDI_LIFESTRIDER
};
