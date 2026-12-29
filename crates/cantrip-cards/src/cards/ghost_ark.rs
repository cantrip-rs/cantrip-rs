use cantrip_api::*;
use cantrip_mechanics::{crew, unearth};
use cantrip_oracle as oracle;

/// "Each artifact creature card in your graveyard gains unearth {3} until end of turn" (CR 611.2c, 613.1f, 702.84a): the cards there that
/// are both as this resolves, and none put there later. One instruction.
fn artifact_creature_cards_gain_unearth(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let q: &dyn Query = g;
    let cards: Vec<ObjectId> = q
        .state()
        .graveyard_cards(item.controller)
        .filter(|&id| q.chars(id).is(CardType::Artifact) && q.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for card in cards {
            g.add_effect(item.object, card, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 1)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_CREWED, crew::this_becomes_crewed),
            artifact_creature_cards_gain_unearth,
            "Repair Barge \u{2014} Whenever this Vehicle becomes crewed, each artifact creature card in your graveyard gains unearth {3} until end of turn.",
        ),
        crew::crew(2, "Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)"),
    ],
    delayed: &[unearth::EXILE, unearth::ability(mana("{3}"), "Unearth {3}")],
    ..oracle::GHOST_ARK
};
