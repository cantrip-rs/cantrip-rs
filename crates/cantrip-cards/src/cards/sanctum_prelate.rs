use cantrip_api::*;
use cantrip_mechanics::choose;
use cantrip_oracle as oracle;

/// "As this creature enters, choose a number." (CR 107.1b, 614.12a): zero or any positive number.
fn choose_a_number(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::number_as_enters(g, entering, 0, u32::MAX, "Choose a number")
}

/// "Noncreature spells with mana value equal to the chosen number can't be cast." (CR 101.2, 601.3, 202.3e): any player's spell,
/// judged as it would be cast and again on the stack once X is announced (CR 601.6). No number chosen stops nothing.
fn noncreature_spells_of_the_chosen_number_cant_be_cast(q: &dyn Query, asker: &Asker, _: PlayerId, spell: ObjectId) -> bool {
    q.chars(spell).is(CardType::Creature) || choose::chosen_number(q, asker) != Some(q.mana_value(spell))
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_a_number),
    spell_rules: &[noncreature_spells_of_the_chosen_number_cant_be_cast],
    ..oracle::SANCTUM_PRELATE
};
