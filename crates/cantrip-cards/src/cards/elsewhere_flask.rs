use cantrip_api::*;
use cantrip_mechanics::{effects, lands::BASIC_LAND_TYPES, text_change, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Choose a basic land type. Each land you control becomes that type until end of turn" (CR 305.7, 608.2d, 611.2c): the type
/// is chosen as this resolves, and only the lands you control then have it.
fn lands_become_the_chosen_type(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let chosen = text_change::one_subtype(g, you, item.object, BASIC_LAND_TYPES.to_vec(), WordUse::Chosen)?;
    let lands: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    instruction(g, |g| {
        for land in lands {
            g.add_effect(item.object, land, EffectKind::SetLandType(chosen), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, effects::draw_a_card, "When this artifact enters, draw a card."),
        ability(
            SACRIFICE_THIS,
            lands_become_the_chosen_type,
            "Sacrifice this artifact: Choose a basic land type. Each land you control becomes that type until end of turn.",
        ),
    ],
    ..oracle::ELSEWHERE_FLASK
};
