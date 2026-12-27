use cantrip_api::*;
use cantrip_mechanics::{dredge, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "create a 0/1 green Plant creature token. If you control seven or more lands with different names, create a 2/2 black
/// Zombie creature token instead." (CR 201.2a-b): an "instead", not an intervening "if", so which token is made is judged once,
/// as the ability resolves (CR 608.2h).
fn plant_or_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let token = if lands::differently_named_lands(g, item.controller) >= 7 { &tokens::ZOMBIE } else { &tokens::PLANT };
    tokens::create(g, item.controller, token, 1)?;
    Ok(())
}

/// "Land cards in your graveyard" (CR 109.5): a land card in the graveyard of the source's controller.
fn land_card_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::graveyard(q.controller(source)) && so_far.is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::LANDFALL,
        plant_or_zombie,
        "Landfall — Whenever a land you control enters, create a 0/1 green Plant creature token. If you control seven or more lands with different names, create a 2/2 black Zombie creature token instead.",
    )],
    // "Land cards in your graveyard have dredge 2." (CR 613.1f, 702.52a)
    statics: &[static_ability(Layer::Ability, land_card_in_your_graveyard, statics::has_delayed_ability::<0>, "Land cards in your graveyard have dredge 2.").everywhere()],
    delayed: &[dredge::ability::<2>("Dredge 2")],
    ..oracle::THE_NECROBLOOM
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLANT, &tokens::ZOMBIE];
