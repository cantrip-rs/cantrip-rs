use cantrip_api::*;
use cantrip_mechanics::{replacements::GAIN_THAT_MUCH_LIFE_PLUS_ONE, tokens, triggers};
use cantrip_oracle as oracle;

/// "If you don't control a Pest creature token" (CR 603.4): no permanent you control is a token creature with the Pest subtype,
/// whichever card made it. Asked again on resolution, as an intervening "if" is.
fn you_dont_control_a_pest_token(q: &dyn Query, asker: &Asker) -> bool {
    let pest = q.words(asker.source).subtype(Subtype::Pest);
    !q.permanents_of(asker.controller)
        .into_iter()
        .any(|id| q.obj(id).token && q.chars(id).is(CardType::Creature) && q.chars(id).has_subtype(pest))
}

/// "Create a 1/1 black and green Pest creature token with 'When this token dies, you gain 1 life.'" (CR 111.1): one token under the
/// ability's controller.
fn create_a_pest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PEST, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::EACH_UPKEEP,
        create_a_pest,
        "At the beginning of each upkeep, if you don't control a Pest creature token, create a 1/1 black and green Pest creature token with \"When this token dies, you gain 1 life.\"",
    )
    .condition(you_dont_control_a_pest_token)],
    replacements: &[GAIN_THAT_MUCH_LIFE_PLUS_ONE],
    ..oracle::PEST_RESCUER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PEST];
