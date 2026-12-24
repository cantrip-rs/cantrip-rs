use cantrip_api::*;
use cantrip_mechanics::{choose, entwine, select, top_of_library};
use cantrip_oracle as oracle;

/// "Sacrifice any number of creatures. You gain 3 life for each creature sacrificed this way." (CR 701.21a, 608.2d): chosen as the spell
/// resolves, none included; the life is one gain (CR 119.10).
fn sacrifice_for_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let eligible: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = choose::any_number_of(g, you, item.object, Purpose::Sacrifice, "", eligible.clone(), eligible)?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    g.gain_life(you, 3 * sacrificed as i32);
    Ok(())
}

/// "Pay any amount of life, then look at that many cards from the top of your library. Put one of those cards into your hand and exile the
/// rest." (CR 119.4, 701.20e): no more than the life total can be paid, and 0 may be (CR 119.4b); with fewer cards than that in the
/// library, all of them are looked at (CR 609.3).
fn pay_life_and_look(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let most = g.payable_resolution_life(you);
    let paid = choose::number(g, you, item.object, 0, most, "Pay life")?;
    g.pay_life(you, paid);
    let looked = top_of_library(g, you, paid as usize);
    if looked.is_empty() {
        return Ok(());
    }
    g.look_at(you, &looked);
    let taken = choose::select(g, you, item.object, Purpose::PutIntoHand, looked.clone(), select::cards(select::exactly(1)))?;
    g.return_to_hand(&taken);
    let rest: Vec<ObjectId> = looked.into_iter().filter(|card| !taken.contains(card)).collect();
    g.exile_all(&rest);
    Ok(())
}

/// Entwined, the creatures are sacrificed first (CR 702.42b), so the life they gain can be paid.
static MODAL: ModalDef = entwine::modal(&[
    mode(sacrifice_for_life, "Sacrifice any number of creatures. You gain 3 life for each creature sacrificed this way."),
    mode(
        pay_life_and_look,
        "Pay any amount of life, then look at that many cards from the top of your library. Put one of those cards into your hand and exile the rest.",
    ),
]);

/// "Entwine {B}" (CR 702.42a).
pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    optional_cost: Some(entwine::cost(cost("{B}"))),
    labels: &["Cast without entwine (choose one)", "Entwine {B} (choose both)"],
    ..oracle::PLUNGE_INTO_DARKNESS
};
