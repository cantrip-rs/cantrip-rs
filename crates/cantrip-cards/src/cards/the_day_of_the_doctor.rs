use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select};
use cantrip_oracle as oracle;

/// "Exile cards from the top of your library until you exile a legendary card. You may play that card for as long as this Saga remains on
/// the battlefield. Put the rest of those exiled cards on the bottom of your library in a random order." (CR 701.13a, 205.4, 611.2b,
/// 401.4): the permission ends as the Saga leaves, and never begins if it already has. The card may be a land, played as the turn's land
/// play (CR 305.1). With no legendary card the whole library is exiled and put back.
fn exile_until_legendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let (exiled, legendary) = library::exile_until(g, you, None, &|q, card| q.chars(card).supertypes.legendary);
    g.end_sentence();
    if let Some(card) = legendary {
        if g.is_on_battlefield(item.object) {
            let grant = PlayGrant { lands: true, expiry: Expiry::WhileOnBattlefield(item.object), ..PlayGrant::CAST };
            g.allow_play(card, you, grant);
        }
        g.end_sentence();
    }
    let rest: Vec<ObjectId> = exiled.into_iter().filter(|&card| Some(card) != legendary).collect();
    library::rest_of_exiled_to_bottom_in_random_order(g, &rest);
    Ok(())
}

const EXILE_ALL_OTHERS: Question = Question::new(
    "ExileAllOtherCreatures",
    "exile all other creatures?",
    "Every creature but the Doctors you chose is exiled. If you do, {source} deals 13 damage to you.",
    "Exile them",
    "Don't exile",
)
.no_default();

/// "Choose up to three Doctors. You may exile all other creatures. If you do, this Saga deals 13 damage to you." (CR 608.2c, 608.2d): the
/// Doctors are permanents of the creature type (CR 205.3m, 612.2), whoever controls them, chosen without targeting. With none chosen all
/// creatures may be exiled (the ruling), and with none to exile the choice is still offered, the damage dealt on a yes.
fn exile_all_but_up_to_three_doctors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let doctor = g.words(item.object).subtype(Subtype::Doctor);
    let doctors: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(doctor)).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Choose, doctors, select::cards(select::up_to(3)).called("Doctor"))?;
    if !effects::ask_may(g, you, item.object, Purpose::Ask(&EXILE_ALL_OTHERS))? {
        return Ok(());
    }
    let others: Vec<ObjectId> = effects::creatures_on_the_battlefield(g).into_iter().filter(|id| !chosen.contains(id)).collect();
    g.exile_all(&others);
    g.end_sentence();
    g.damage(item.object, Target::Player(you), 13);
    Ok(())
}

const EXILE_AND_PLAY: &str = "I, II, III \u{2014} Exile cards from the top of your library until you exile a legendary card. You may play that card for as long as this Saga remains on the battlefield. Put the rest of those exiled cards on the bottom of your library in a random order.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, exile_until_legendary, EXILE_AND_PLAY),
        chapter(2, exile_until_legendary, EXILE_AND_PLAY),
        chapter(3, exile_until_legendary, EXILE_AND_PLAY),
        chapter(4, exile_all_but_up_to_three_doctors, "IV \u{2014} Choose up to three Doctors. You may exile all other creatures. If you do, this Saga deals 13 damage to you."),
    ],
    ..oracle::THE_DAY_OF_THE_DOCTOR
};
