use cantrip_api::*;
use cantrip_mechanics::{choose, select, targets};
use cantrip_oracle as oracle;

/// "As this Aura enters, choose a creature. Enchanted creature is a copy of the chosen creature" (CR 614.12a, 613.2a): any
/// creature on the battlefield, the enchanted one too, and none entering with the Aura. Its copiable values are fixed as it is
/// chosen (the rulings), so nothing that happens to it later changes the copy.
fn choose_what_the_enchanted_creature_copies(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let permanents = g.state().battlefield().to_vec();
    let rule = Selection::new(select::as_many_as_can(1)).with(select::CREATURE).called("creature");
    choose::object_as_enters(g, entering, permanents, rule)?;
    entering.attached_is_copy = entering.chosen_object.map(|chosen| (g.copiable_values(chosen), Duration::AsLongAs(g.card_id(&CARD), 0)));
    Ok(())
}

/// "Enchanted creature is a copy": while this Aura is attached to it and has this text. A static ability of layer 1 applies whatever
/// later layers take from the Aura (CR 613.1), but not once the Aura is itself a copy of something else.
fn this_enchants_it(q: &dyn Query, e: &ContinuousEffect) -> bool {
    q.attached_to(e.source) == Some(e.affected) && q.card_table().texts(q.state(), q.obj(e.source)).any(|text| text == q.card_id(&CARD))
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    enters: Some(choose_what_the_enchanted_creature_copies),
    lasting: &[Lasting { text: "{source} enchants it", holds: this_enchants_it }],
    ..oracle::METAMORPHIC_ALTERATION
};
