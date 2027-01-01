use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, targets, tokens};
use cantrip_oracle as oracle;

/// "Exile target player's graveyard. You gain 1 life for each card exiled this way." (CR 406.2, 608.2c, 119.3)
fn exile_graveyard_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let exiled = g.exile_all(&cards);
    g.end_sentence();
    let gained = library::still_exiled(g, &exiled).len() as i32;
    g.gain_life(item.controller, gained);
    Ok(())
}

/// "Search your library for up to two land cards, put them onto the battlefield tapped, then shuffle." (CR 701.23, 701.24)
fn search_two_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_battlefield(g, item.controller, item.object, select::land_cards(select::up_to(2)), true)?;
    Ok(())
}

/// "Create two 2/2 green Bear creature tokens." (CR 111.2)
fn two_bears(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::BEAR, 2)?;
    Ok(())
}

/// "Put two +1/+1 counters on each creature you control." (CR 122.1a): those its controller controls then, the Bears made
/// before it among them.
fn counters_on_your_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 2);
    Ok(())
}

/// "Choose two" (CR 700.2d): the modes are carried out in the order printed (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(exile_graveyard_and_gain, "Exile target player's graveyard. You gain 1 life for each card exiled this way.").targets(&[targets::PLAYER]),
    mode(search_two_lands, "Search your library for up to two land cards, put them onto the battlefield tapped, then shuffle."),
    mode(two_bears, "Create two 2/2 green Bear creature tokens."),
    mode(counters_on_your_creatures, "Put two +1/+1 counters on each creature you control."),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::TITANIAS_COMMAND };

pub static EXTRA: &[&CardDef] = &[&tokens::BEAR];
