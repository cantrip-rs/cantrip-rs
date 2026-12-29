use cantrip_api::*;
use cantrip_mechanics::crew::crew;
use cantrip_mechanics::{effects, select, triggers};
use cantrip_oracle as oracle;

/// "You may put a Hero creature card from your hand onto the battlefield." (CR 608.2c-d): the Hero creature cards in your hand
/// as the mode resolves, the one you choose, or none, put onto the battlefield under your control (CR 110.2).
fn put_a_hero_from_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    // "Hero" is read through the words of this card's text (CR 612).
    let hero = g.words(item.object).subtype(Subtype::Hero);
    let heroes: Vec<ObjectId> = {
        let q: &dyn Query = g;
        q.hand_of(you).iter().copied().filter(|&id| q.chars(id).is(CardType::Creature) && q.chars(id).has_subtype(hero)).collect()
    };
    let chosen = cantrip_mechanics::choose::select(g, you, item.object, Purpose::PutOntoBattlefield, heroes, select::cards(select::up_to(1)))?;
    if let Some(&card) = chosen.first() {
        g.put_onto_battlefield(card, you, false)?;
    }
    Ok(())
}

/// "Target Hero creature card in your graveyard" (CR 115.1, 404.1): a creature card with the Hero subtype, read as the target is
/// chosen and as it resolves, that is in your graveyard.
fn hero_creature_card_in_your_graveyard(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Object(card) = t else { return false };
    let hero = q.words(asker.source).subtype(Subtype::Hero);
    q.state().graveyard_cards(asker.controller).any(|id| id == card) && q.chars(card).is(CardType::Creature) && q.chars(card).has_subtype(hero)
}

static MODAL: ModalDef = modes(&[
    mode(put_a_hero_from_your_hand, "You may put a Hero creature card from your hand onto the battlefield."),
    mode(effects::return_first_target_to_hand, "Return target Hero creature card from your graveyard to your hand.")
        .targets(&[target(hero_creature_card_in_your_graveyard)]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            &MODAL,
            "Whenever this Vehicle enters or attacks, choose one \u{2014}\n\u{2022} You may put a Hero creature card from your hand onto the battlefield.\n\u{2022} Return target Hero creature card from your graveyard to your hand.",
        ),
        crew(3, "Crew 3"),
    ],
    ..oracle::AVENGERS_QUINJET
};
