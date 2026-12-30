use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// The card types the Archon offers, in its own words' order.
const TYPES: &[&str] = &["Artifact", "Enchantment", "Instant", "Sorcery", "Planeswalker"];

/// "As this creature enters, choose artifact, enchantment, instant, sorcery, or planeswalker" (CR 614.12a, 607.2d).
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..TYPES.len() as u8)
}

/// "Players can't cast spells of the chosen type" (CR 101.2, 601.3): no player, the Archon's controller among them, may cast a spell
/// that has the type as it would be cast; a face-down spell has only the type creature (CR 708.2a). With no type chosen nothing is
/// stopped.
fn no_spells_of_the_chosen_type(q: &dyn Query, asker: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    choose::chosen_card_type(q, asker).is_none_or(|chosen| !q.chars(spell).is(chosen))
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: TYPES,
    spell_rules: &[no_spells_of_the_chosen_type],
    ..oracle::ARCHON_OF_VALORS_REACH
};
