use cantrip_api::*;
use cantrip_mechanics::statics::{have_trample, other_creatures_you_control};
use cantrip_mechanics::{choose_from_hand, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// A 5/5 green Tyranid creature token (CR 111.4, 205.3m). Old One Eye's enters trigger makes it.
static TYRANID: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(5),
    toughness: Some(5),
    ..token!(Tyranid)
};

/// "Create a 5/5 green Tyranid creature token" (CR 111.1): one `TYRANID` under the controller of the resolving ability.
fn create_tyranid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &TYRANID, 1)?;
    Ok(())
}

const DISCARD_TWO: Question = Question::new("Discard", "discard two cards?", "If you do, return this card from your graveyard to your hand", "Discard two", "Don't discard");

/// "You may discard two cards. If you do, return this card from your graveyard to your hand" (CR 608.2d, 701.9, 118.12): both cards or
/// none, so nothing is asked of a hand with fewer than two, whose size every player knows; the card returns only once two were
/// discarded.
fn discard_two_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    if g.state().zone(Zone::hand(you)).len() < 2 || !effects::ask_may(g, you, item.object, Purpose::Ask(&DISCARD_TWO))? {
        return Ok(());
    }
    let chosen = choose_from_hand(g, you, item.object, 2)?;
    if g.discard_together(&chosen).len() == 2 {
        effects::return_this_to_hand(g, item)?;
    }
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&TYRANID];

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, other_creatures_you_control, have_trample, "Other creatures you control have trample.")],
    abilities: &[
        triggered(triggers::THIS_ENTERS, create_tyranid, "When Old One Eye enters, create a 5/5 green Tyranid creature token."),
        triggered(
            triggers::YOUR_FIRST_MAIN_PHASE,
            discard_two_then_return,
            "Fast Healing — At the beginning of your first main phase, you may discard two cards. If you do, return this card from your graveyard to your hand.",
        )
        .functions_in(IN_A_GRAVEYARD),
    ],
    ..oracle::OLD_ONE_EYE
};
