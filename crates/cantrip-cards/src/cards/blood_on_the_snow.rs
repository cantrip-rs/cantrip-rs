use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

fn creature_or_planeswalker(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Creature) || q.chars(card).is(CardType::Planeswalker))
}

const CREATURE_OR_PLANESWALKER: select::Part = select::part(&(creature_or_planeswalker as SelectFn), 0, "");

/// "Then return a creature or planeswalker card with mana value X or less from your graveyard to the battlefield, where X is the amount
/// of {S} spent to cast this spell" (CR 608.2c-d, 107.4h, 202.3): not a target, so a card just destroyed may be chosen, and one is
/// whenever there is one (the 2021-02-05 rulings).
fn return_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let x = g.history().mana_from_spent_to_cast(item.object, SourceKind::Snow);
    let graveyard = g.state().zone(Zone::graveyard(you)).to_vec();
    let rule = select::Selection::of(select::as_many_as_can(1), &[CREATURE_OR_PLANESWALKER])
        .with(select::mana_value_at_most(x))
        .called("creature or planeswalker");
    for card in choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, rule)? {
        g.put_onto_battlefield(card, you, false)?;
    }
    Ok(())
}

fn destroy_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_creatures(g, item)?;
    return_a_card(g, item)
}

fn destroy_planeswalkers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_all_of_type::<{ CardType::Planeswalker as u8 }>(g, item)?;
    return_a_card(g, item)
}

/// "Choose one" (CR 700.2a): the return follows whichever mode was chosen (the 2021-02-05 ruling), so each mode ends with it.
static MODAL: ModalDef = modes(&[mode(destroy_creatures, "Destroy all creatures."), mode(destroy_planeswalkers, "Destroy all planeswalkers.")]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::BLOOD_ON_THE_SNOW
};
