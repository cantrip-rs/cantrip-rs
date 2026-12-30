use cantrip_api::*;
use cantrip_mechanics::{choose_color, chosen_type};
use cantrip_oracle as oracle;

/// The 2/2 token, its color and creature type standing for the chosen ones, which `create_the_chosen_token` puts in their place.
static TOKEN: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::White)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Shapeshifter)
};

/// "As this artifact enters, choose a color and a creature type" (CR 614.12a, 607.2d).
fn choose_color_and_creature_type(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.chosen_color = Some(choose_color(g, entering.controller, entering.object)?);
    chosen_type::choose_creature_type(g, entering)?;
    Ok(())
}

/// "Create a 2/2 creature token of the chosen color and type": named for the chosen type (CR 111.4). With nothing chosen there is no
/// token to describe, and none is made (CR 607.5a).
fn create_the_chosen_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let by = g.linked(item);
    let (Some(color), Some(subtype)) = (g.state().chosen_color(by), g.state().chosen_subtype(by)) else { return Ok(()) };
    let chosen = Words::NONE
        .changed(Word::Color(Color::White), Word::Color(color))
        .changed(Word::Subtype(Subtype::Shapeshifter), Word::Subtype(subtype));
    let token = g.card_id(&TOKEN);
    g.create_tokens_worded(&[(token, item.controller)], false, None, chosen)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(choose_color_and_creature_type),
    abilities: &[ability(cost("{5}").and(TAP), create_the_chosen_token, "{5}, {T}: Create a 2/2 creature token of the chosen color and type.")],
    ..oracle::VOLRATHS_LABORATORY
};

pub static EXTRA: &[&CardDef] = &[&TOKEN];
