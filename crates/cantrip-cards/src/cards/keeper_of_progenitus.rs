use cantrip_api::*;
use cantrip_mechanics::mana;
use cantrip_oracle as oracle;

/// "Whenever a player taps a Mountain, Forest, or Plains for mana" (CR 106.12a, 605.1b, 612.2): any player's land with any of
/// the three types as it is tapped, once for each tap, the words read through this card's text.
fn a_mountain_forest_or_plains_tapped_for_mana(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    let (land, player, produced) = mana::land_tapped_for_mana(q, event)?;
    let (words, chars) = (q.words(source), q.chars(land));
    if ![Subtype::Mountain, Subtype::Forest, Subtype::Plains].into_iter().any(|t| chars.has_subtype(words.subtype(t))) {
        return None;
    }
    mana::that_land_produced(land, player, produced)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::TAPPED, a_mountain_forest_or_plains_tapped_for_mana),
        mana::add_one_mana_of_any_type_that_land_produced,
        "Whenever a player taps a Mountain, Forest, or Plains for mana, that player adds one mana of any type that land produced.",
    )
    .mana_ability(TriggeredMana::OneOfProduced)],
    ..oracle::KEEPER_OF_PROGENITUS
};
