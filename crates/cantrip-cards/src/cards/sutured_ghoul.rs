use cantrip_api::*;
use cantrip_mechanics::{graveyards, select};
use cantrip_oracle as oracle;

/// "As this creature enters, exile any number of creature cards from your graveyard" (CR 614.1c, 614.12): a replacement effect, not a
/// trigger (`graveyards::as_this_enters_exile_creature_cards`).
fn as_enters_exile_any_number_of_creature_cards(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    graveyards::as_this_enters_exile_creature_cards(g, entering, select::ANY_NUMBER)?;
    Ok(())
}

/// "Sutured Ghoul's power is equal to the total power of the exiled cards and its toughness is equal to their total toughness" (CR
/// 604.3, 607.2b): a characteristic-defining ability over the cards linked to it, read through the layers, each card's power and
/// toughness as the card has them (CR 613.4a); with none exiled it is 0/0 and dies as a state-based action.
fn power_and_toughness_of_the_exiled_cards(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let exiled = q.exiled_with(q.linked_to(source));
    chars.power = Some(exiled.iter().map(|&card| q.chars_with_defined_pt(card).power.unwrap_or(0)).sum());
    chars.toughness = Some(exiled.iter().map(|&card| q.chars_with_defined_pt(card).toughness.unwrap_or(0)).sum());
}

pub static CARD: CardDef = CardDef {
    enters: Some(as_enters_exile_any_number_of_creature_cards),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_and_toughness_of_the_exiled_cards,
        "Sutured Ghoul's power is equal to the total power of the exiled cards and its toughness is equal to their total toughness.",
    )
    .lost_pt(0, 0)],
    ..oracle::SUTURED_GHOUL
};
