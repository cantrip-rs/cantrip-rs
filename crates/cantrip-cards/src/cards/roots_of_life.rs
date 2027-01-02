use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects};
use cantrip_oracle as oracle;

/// "As this enchantment enters, choose Island or Swamp." (CR 614.12a, 607.2d): the two types are the words of the text it enters
/// with, so a text-changing effect changes what is offered (CR 612.2).
fn enters_choosing_island_or_swamp(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let words = g.words_as_enters(entering);
    let choices = [Subtype::Island, Subtype::Swamp].map(|land_type| words.subtype(land_type)).to_vec();
    chosen_type::choose_type_among(g, entering, choices)?;
    Ok(())
}

/// "Whenever a land of the chosen type an opponent controls becomes tapped" (CR 701.26a, 603.2): by any means, for mana or not. The
/// type and the controller are the land's as it becomes tapped.
fn a_land_of_the_chosen_type_an_opponent_controls_becomes_tapped(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Tapped { permanent: land, .. } = *event else { return None };
    let chosen = q.state().chosen_subtype(q.linked_to(me))?;
    let chars = q.chars(land);
    let theirs = q.state().opponents(me.controller).any(|opponent| opponent == q.controller(land));
    if theirs && chars.is(CardType::Land) && chars.has_subtype(chosen) { Fired::about(Target::Object(land)) } else { None }
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters_choosing_island_or_swamp),
    abilities: &[triggered(
        when_asked(EventMask::TAPPED, a_land_of_the_chosen_type_an_opponent_controls_becomes_tapped),
        effects::gain_life_amount::<1>,
        "Whenever a land of the chosen type an opponent controls becomes tapped, you gain 1 life.",
    )],
    ..oracle::ROOTS_OF_LIFE
};
