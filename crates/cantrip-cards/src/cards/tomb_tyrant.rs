use cantrip_api::*;
use cantrip_mechanics::library::random_of;
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::{lands, targets};
use cantrip_oracle as oracle;

/// The Zombie creature cards in `player`'s graveyard (CR 109.2b, 612.2: "Zombie" is this card's word).
fn zombie_creature_cards(q: &dyn Query, source: ObjectId, player: PlayerId) -> Vec<ObjectId> {
    let zombie = q.words(source).subtype(Subtype::Zombie);
    q.graveyard_of(player)
        .iter()
        .copied()
        .filter(|&card| {
            let chars = q.chars(card);
            chars.is(CardType::Creature) && chars.has_subtype(zombie)
        })
        .collect()
}

/// "Activate only ... if there are at least three Zombie creature cards in your graveyard" (CR 602.5): asked before the
/// ability is begun, so a Zombie sacrificed for the cost does not count toward the three.
fn three_zombie_cards(q: &dyn Query, asker: &Asker) -> bool {
    zombie_creature_cards(q, asker.source, asker.controller).len() >= 3
}

/// "Return a Zombie creature card at random from your graveyard to the battlefield": picked as the ability resolves, the
/// sacrificed creature among them if it is a Zombie card there now.
fn return_a_zombie_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = zombie_creature_cards(g, item.object, item.controller);
    if let Some(card) = random_of(g, &cards) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, other_of_subtype_you_control::<{ lands::sub(Subtype::Zombie) }>, plus_pt::<1, 1>, "Other Zombies you control get +1/+1.")],
    abilities: &[ability(
        cost("{2}{B}, {T}").and(sacrifice(1, targets::filters::creature)),
        return_a_zombie_at_random,
        "{2}{B}, {T}, Sacrifice a creature: Return a Zombie creature card at random from your graveyard to the battlefield. Activate only during your turn and only if there are at least three Zombie creature cards in your graveyard.",
    )
    .timing(Timing::OwnTurn)
    .condition(three_zombie_cards)],
    ..oracle::TOMB_TYRANT
};
