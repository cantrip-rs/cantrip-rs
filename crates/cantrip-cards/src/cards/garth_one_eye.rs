use cantrip_api::*;
use cantrip_mechanics::{choose, copy};
use cantrip_oracle as oracle;

/// The six names of Garth's text, in its order.
static NAMES: [&CardDef; 6] = [
    &crate::disenchant::CARD,
    &crate::braingeyser::CARD,
    &crate::terror::CARD,
    &crate::shivan_dragon::CARD,
    &crate::regrowth::CARD,
    &crate::black_lotus::CARD,
];

/// "Choose a card name that hasn't been chosen from among [six]. Create a copy of the card with the chosen name. You may cast the copy."
/// (CR 201.4, 707.13, 608.2d, 608.2g): the name is chosen as the ability resolves, one this Garth has not had chosen for it, whoever
/// controlled it then and whether or not the copy was cast; a new Garth begins anew (CR 400.7). With all six chosen there is no name to
/// choose and nothing to copy (CR 101.3). The copy is created and cast from outside the game (CR 707.13) as this resolves, its costs paid, a creature or an artifact becoming a token
/// (CR 707.10f), or ceases to exist (CR 707.10a).
fn choose_a_name_and_may_cast_a_copy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let garth = g.linked(item);
    let chosen = g.state().chosen_cards(garth);
    let left: Vec<CardId> = NAMES.iter().map(|def| g.card_id(def)).filter(|name| !chosen.contains(name)).collect();
    if left.is_empty() {
        return Ok(());
    }
    let picked = choose::one_of(g, item.controller, item.object, left.iter().map(|&name| Label::Name(name)).collect())?;
    let Some(&name) = left.get(picked as usize) else { return Ok(()) };
    g.remember_another_chosen_name(garth, name);
    g.end_sentence();
    if let Some(copy) = g.create_copy_of_card(name, item.controller, ZoneKind::Sideboard) {
        copy::may_cast_this_copy(g, item.controller, copy, CastTerms::default())?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        TAP,
        choose_a_name_and_may_cast_a_copy,
        "{T}: Choose a card name that hasn't been chosen from among Disenchant, Braingeyser, Terror, Shivan Dragon, Regrowth, and Black Lotus. Create a copy of the card with the chosen name. You may cast the copy. (You still pay its costs.)",
    )],
    ..oracle::GARTH_ONE_EYE
};
