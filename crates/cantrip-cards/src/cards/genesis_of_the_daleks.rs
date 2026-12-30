use cantrip_api::history::EventQuery;
use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, villainous};
use cantrip_oracle as oracle;

/// "Create a 3/3 black Dalek artifact creature token with menace for each lore counter on Genesis of the Daleks." (CR 111.1, 608.2h): the
/// counters as the chapter resolves, or those it had as it left.
fn a_dalek_for_each_lore_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lore = g.obj(item.object).counters(CounterKind::Lore).max(0) as u32;
    tokens::create(g, item.controller, &tokens::DALEK, lore)?;
    Ok(())
}

/// The first option of the villainous choice, as the player facing it reads them (`labels`); the other destroys the non-Daleks.
const DESTROY_THE_DALEKS: u8 = 0;

/// "The total power of Daleks that died this turn" (CR 608.2h, 700.4): each permanent that was a Dalek as it last was on the battlefield,
/// whoever controlled it, with the power it had there; a total below zero is zero (CR 107.1b).
fn total_power_of_daleks_that_died_this_turn(q: &dyn Query, dalek: Subtype) -> i32 {
    let state = q.state();
    let died = q.history().select(EventQuery::kind(EventMask::ZONE_CHANGE).from(ZoneKind::Battlefield).to(ZoneKind::Graveyard).this_turn());
    let powers = died.filter_map(|record| match record.event {
        Event::ZoneChange { old, .. } => state.last_known(old).filter(|known| known.subtypes.has(dalek)).and_then(|known| known.power),
        _ => None,
    });
    powers.map(i32::from).sum::<i32>().max(0)
}

/// "Target opponent faces a villainous choice" (CR 701.55a): "destroy all Dalek creatures and each of your opponents loses life equal to
/// the total power of Daleks that died this turn", those destroyed just now among them, "or destroy all non-Dalek creatures". The word
/// Dalek is read through this card's text (CR 612.2).
fn destroy_the_daleks_or_the_others(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    let dalek = g.words(item.object).subtype(Subtype::Dalek);
    let card = item.ability.card;
    let options = [Label::Card(card, DESTROY_THE_DALEKS), Label::Card(card, 1)];
    villainous::each_faces_a_choice(g, item, &[opponent], options, |g, _, chosen| {
        let daleks = chosen == DESTROY_THE_DALEKS;
        let creatures: Vec<ObjectId> = g.state().battlefield().to_vec();
        let destroyed: Vec<ObjectId> = creatures
            .into_iter()
            .filter(|&id| {
                let chars = g.chars(id);
                chars.is(CardType::Creature) && chars.has_subtype(dalek) == daleks
            })
            .collect();
        g.destroy_all(&destroyed);
        if daleks {
            let total = total_power_of_daleks_that_died_this_turn(g, dalek);
            g.each_opponent_loses_life(item.controller, total);
        }
        Ok(())
    })
}

const CREATE_DALEKS: &str =
    "I, II, III \u{2014} Create a 3/3 black Dalek artifact creature token with menace for each lore counter on Genesis of the Daleks.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, a_dalek_for_each_lore_counter, CREATE_DALEKS),
        chapter(2, a_dalek_for_each_lore_counter, CREATE_DALEKS),
        chapter(3, a_dalek_for_each_lore_counter, CREATE_DALEKS),
        chapter(
            4,
            destroy_the_daleks_or_the_others,
            "IV \u{2014} Target opponent faces a villainous choice \u{2014} Destroy all Dalek creatures and each of your opponents loses life equal to the total power of Daleks that died this turn, or destroy all non-Dalek creatures.",
        )
        .targets(&[targets::OPPONENT]),
    ],
    labels: &[
        "Destroy all Dalek creatures, and each opponent of the Saga's controller loses life equal to the total power of Daleks that died this turn",
        "Destroy all non-Dalek creatures",
    ],
    ..oracle::GENESIS_OF_THE_DALEKS
};

pub static EXTRA: &[&CardDef] = &[&tokens::DALEK];
