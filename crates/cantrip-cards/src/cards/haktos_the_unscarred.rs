use cantrip_api::*;
use cantrip_mechanics::{library, statics};
use cantrip_oracle as oracle;

/// "As Haktos enters, choose 2, 3, or 4 at random" (CR 614.1c, 607.2d): kept on the permanent for the ability below, and no part of
/// what a copy of it copies, which makes a choice of its own.
fn choose_at_random(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.chosen_number = library::random_of(g, &[2, 3, 4]);
    Ok(())
}

/// "Protection from each mana value other than the chosen number" (CR 702.16a, 202.3): where no number was chosen - it became
/// Haktos after it had entered - there is no number for a mana value to be other than, and it has no such protection (the ruling).
fn protection_from_all_but_the_chosen(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    if let Some(chosen) = q.state().chosen_number(q.linked_to(source)) {
        chars.protect_from_mana_values(ManaValueSet::of(chosen).others());
    }
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_at_random),
    statics: &[
        static_ability(Layer::Ability, statics::itself, statics::attacks_each_combat_if_able, "Haktos attacks each combat if able."),
        static_ability(
            Layer::Ability,
            statics::itself,
            protection_from_all_but_the_chosen,
            "Haktos has protection from each mana value other than the chosen number.",
        ),
    ],
    ..oracle::HAKTOS_THE_UNSCARRED
};
