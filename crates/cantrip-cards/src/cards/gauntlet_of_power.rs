use cantrip_api::*;
use cantrip_mechanics::mana::{self, aura_enters_choosing_a_color};
use cantrip_mechanics::statics::plus_pt;
use cantrip_oracle as oracle;

/// "Creatures of the chosen color" (CR 607.2d, 613.4c): anyone's, as the color layer made them; none while no color is chosen.
fn creatures_of_the_chosen_color(q: &dyn LayerQuery, source: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Creature) && q.state().chosen_color(q.linked_to(source)).is_some_and(|color| so_far.colors.has(color))
}

/// "Whenever a basic land is tapped for mana of the chosen color" (CR 106.12a, 605.1b): anyone's basic land whose mana included
/// that color.
fn a_basic_land_tapped_for_the_chosen_color(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (land, _, produced) = mana::land_tapped_for_mana(q, event)?;
    let color = q.state().chosen_color(q.linked_to(asker))?;
    if !q.chars(land).supertypes.basic || produced.get(color.mana()) == 0 {
        return None;
    }
    Fired::about(Target::Object(land))
}

pub static CARD: CardDef = CardDef {
    enters: Some(aura_enters_choosing_a_color),
    statics: &[static_ability(Layer::PtModify, creatures_of_the_chosen_color, plus_pt::<1, 1>, "Creatures of the chosen color get +1/+1.")],
    // "Its controller adds an additional one mana of that color": the land's controller.
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, a_basic_land_tapped_for_the_chosen_color),
        mana::enchanted_permanents_controller_adds_the_chosen_color,
        "Whenever a basic land is tapped for mana of the chosen color, its controller adds an additional one mana of that color.",
    )
    .mana_ability(TriggeredMana::ChosenColor)],
    ..oracle::GAUNTLET_OF_POWER
};
