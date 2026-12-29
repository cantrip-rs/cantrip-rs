use cantrip_api::*;
use cantrip_mechanics::{hand, sacrifice_chosen, targets};
use cantrip_oracle as oracle;

/// "Continue the Pilgrimage — Sacrifice a creature. If you do, draw a card, then you may put a creature card and/or a land card
/// from your hand onto the battlefield." (CR 701.21a, 118.12, 608.2c): only the draw and the putting depend on the sacrifice.
fn continue_the_pilgrimage(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if sacrifice_chosen(g, you, item.object, 1, |c| c.is(CardType::Creature))?.is_empty() {
        return Ok(());
    }
    g.end_sentence();
    g.draw(you, 1);
    g.end_sentence();
    hand::may_put_a_creature_card_and_or_a_land_card_onto_battlefield(g, item)
}

/// "Find Another Way — Return one or two target permanent cards from your graveyard to your hand": those still legal (CR 608.2b).
fn find_another_way(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.return_to_hand(&targets::legal_objects(g, item));
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(continue_the_pilgrimage, "Continue the Pilgrimage \u{2014} Sacrifice a creature. If you do, draw a card, then you may put a creature card and/or a land card from your hand onto the battlefield."),
    mode(find_another_way, "Find Another Way \u{2014} Return one or two target permanent cards from your graveyard to your hand.")
        .targets(&[targets::PERMANENT_CARD_IN_YOUR_GRAVEYARD.between(1, 2)]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::YUNAS_DECISION };
