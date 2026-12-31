use cantrip_api::*;
use cantrip_mechanics::{choose, targets};
use cantrip_oracle as oracle;

/// The card types on offer, in the order of the first three `labels`.
const TYPES: [CardType; 3] = [CardType::Artifact, CardType::Creature, CardType::Land];

/// "Choose artifact, creature, or land. Tap all untapped permanents of the chosen type target player controls, or untap all
/// tapped permanents of that type that player controls." (CR 608.2d, 701.26): both choices are made as this resolves (the
/// ruling), the permanents of that type the player controls then, and they change together.
fn turn_about(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let card = g.card_id(&CARD);
    let kind = choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1), Label::Card(card, 2)])?;
    let untap = choose::one_of(g, item.controller, item.object, vec![Label::Card(card, 3), Label::Card(card, 4)])? == 1;
    let permanents: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(TYPES[kind as usize]) && g.obj(id).tapped == untap).collect();
    if untap {
        g.untap_together(&permanents);
    } else {
        g.tap_together(&permanents);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::PLAYER], turn_about),
    labels: &["Artifact", "Creature", "Land", "Tap", "Untap"],
    ..oracle::TURNABOUT
};
