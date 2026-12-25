use cantrip_api::*;
use cantrip_mechanics::effects::as_this_enters_choose_a_nonland_card_name;
use cantrip_mechanics::library::object_has_name;
use cantrip_oracle as oracle;

/// "Spells with the chosen name can't be cast." (CR 101.2, 601.3): any player's spell, judged by its name as it would be cast.
/// No name chosen (CR 614.12a) stops nothing. A spell already on the stack when Nevermore enters is not affected (the ruling).
fn chosen_name_spells_cant_be_cast(q: &dyn Query, asker: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    !q.state().chosen_card(q.linked_to(asker)).is_some_and(|name| object_has_name(q, spell, name))
}

pub static CARD: CardDef = CardDef {
    enters: Some(as_this_enters_choose_a_nonland_card_name),
    spell_rules: &[chosen_name_spells_cant_be_cast],
    ..oracle::NEVERMORE
};
