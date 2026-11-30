use cantrip_api::*;
use cantrip_mechanics::chosen_type::enters_choosing_a_creature_type;
use cantrip_oracle as oracle;

/// "Creature spells of the chosen type" (CR 601.3, 205.3): the card on top as the spell it would be, a creature that is the
/// creature type chosen as this permanent entered (CR 614.12a, 607.2d) - a changeling creature card is every type (CR
/// 702.73a). Two Realmwalkers each read their own choice (`Query::linked_to`); with none chosen (a copy that never entered)
/// nothing is of it, not even a creature with no creature types (the 2021-02-05 ruling).
fn creature_spell_of_the_chosen_type(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    let c = q.chars(card);
    c.is(CardType::Creature) && q.state().chosen_subtype(q.linked_to(asker)).is_some_and(|chosen| c.has_subtype(chosen))
}

/// "As this creature enters, choose a creature type" (CR 614.12a). "You may look at the top card of your library any time"
/// (CR 401.5), and "you may cast creature spells of the chosen type from the top of your library" (CR 601.3): for their
/// costs, at their usual timing, and never a land played from there (the rulings).
pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_a_creature_type),
    play_rules: &[PlayRule::LookAtLibraryTop, PlayRule::LibraryTopSpells(creature_spell_of_the_chosen_type, None)],
    ..oracle::REALMWALKER
};
