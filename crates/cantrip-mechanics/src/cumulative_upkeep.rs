//! Cumulative upkeep [cost] (CR 702.24a): "At the beginning of your upkeep, if this permanent is on the battlefield, put an
//! age counter on this permanent. Then you may pay [cost] for each age counter on it. If you don't, sacrifice it." Aboroth,
//! Firestorm Hellkite, Gallowbraid, Illusionary Forces, Illusionary Wall, Jötun Grunt, Morinfen, Phyrexian Soulgorger,
//! Sheltering Ancient, Uktabi Efreet, Volunteer Reserves, Wall of Shards and Yavimaya Ants print it, as do the cards that pay with
//! an action: Braid of Fire, Herald of Leshrac, Karplusan Minotaur, Psychic Vortex, Thought Lash, Varchild's War-Riders and Vexing
//! Sphinx.
//!
//! A card with cumulative upkeep lists `cumulative_upkeep!(payment, text)` among its `abilities`, `payment` being one
//! [`Payment`]: the cost paid once for each age counter. The whole is paid or none of it (CR 702.24a: "partial payments
//! aren't allowed"): the payer is asked once, before anything is paid, and only if every one of the payments can be made;
//! each choice the cost has (which creature to sacrifice, which opponent gains the life, which creature gets the counter,
//! which graveyard) is made separately for each age counter. Each instance triggers separately, and counts the permanent's
//! age counters as it resolves, not only the ones it put (CR 702.24b).
//!
//! The payments the engine pays as costs are multiplied by the age counters; mana-bearing costs use
//! `may_pay_cumulative_upkeep` so the mana restriction can recognize the keyword cost (CR 106.6). The others are
//! asked and made here in the order the cost says.
//!
//! A cost with "or" ("Cumulative upkeep {G} or {W}") is chosen separately for each age counter (CR 702.24a), which is what a
//! hybrid symbol for each counter pays (CR 107.4e): `Payment::Mana(mana("{G/W}"))`.
//!
//! An Aura that says "Enchanted creature has 'Cumulative upkeep {1}'" grants the ability, so it is the creature's: the creature
//! gets the counter, its controller pays, and it is sacrificed. Decomposition and Mana Chains print it.
//!
//! What was done is told once for each ability that resolves (`Event::CumulativeUpkeep`), for the abilities that trigger on the
//! cost paid or not: `A_PLAYER_DOESNT_PAY_THIS`, and Balduvian Fallen's and Hibernation's End's own.

use crate::{choose, library, select};
use cantrip_api::*;

#[doc(hidden)]
pub use cantrip_api as api;

/// The cost of a cumulative upkeep ability, paid once for each age counter (CR 702.24a).
#[derive(Clone, Copy)]
pub enum Payment {
    /// "Cumulative upkeep {1}": mana, the cost multiplied by the age counters.
    Mana(ManaCost),
    /// Mana and life paid together for each age counter, as on Infernal Darkness (CR 702.24a).
    ManaAndLife(ManaCost, u8),
    /// "Cumulative upkeep--Pay 1 life.": this much life for each age counter (CR 119.4).
    Life(u8),
    /// "Cumulative upkeep--Sacrifice a creature.": one permanent that passes the filter for each age counter, each a different
    /// one, the permanent itself included (Phyrexian Soulgorger's ruling).
    Sacrifice(ObjectFilter),
    /// "Cumulative upkeep--Put a -1/-1 counter on this creature.": one for each age counter, put on the permanent itself.
    PutMinusOneMinusOneCounterOnThis,
    /// "Cumulative upkeep--Put a +1/+1 counter on a creature an opponent controls.": one for each age counter, each on a
    /// creature chosen separately, not targeted (Sheltering Ancient's rulings).
    PutPlusOnePlusOneCounterOnAnOpposingCreature,
    /// "Cumulative upkeep--An opponent gains 1 life.": this much for each age counter, each to an opponent chosen separately
    /// (Wall of Shards's ruling); a cost that can't be paid while they can't gain life (CR 119.7).
    OpponentGainsLife(u8),
    /// "Cumulative upkeep--Put two cards from a single graveyard on the bottom of their owner's library.": two cards of one
    /// graveyard for each age counter, a graveyard chosen separately for each (Jötun Grunt's ruling).
    TwoCardsFromAGraveyardOnTheBottom,
    /// "Cumulative upkeep--Add {R}.": one mana of this type for each age counter; adding it is the cost (Braid of Fire's ruling),
    /// so nothing makes it unpayable.
    AddMana(Mana),
    /// "Cumulative upkeep--Flip a coin.": one flip for each age counter, every one made once the first is (Karplusan Minotaur's
    /// ruling).
    FlipACoin,
    /// "Cumulative upkeep--Draw a card.": one for each age counter, however few cards are in the library, and paid although some
    /// of the draws are replaced (Psychic Vortex's rulings, CR 118.11); a cost that can't be paid by a player who can't draw that
    /// many (CR 121.3).
    DrawACard,
    /// "Cumulative upkeep--Exile the top card of your library.": one for each age counter, of a library that has that many.
    ExileTheTopCardOfYourLibrary,
    /// "Cumulative upkeep--Discard a card.": one for each age counter.
    DiscardACard,
    /// "Cumulative upkeep--Gain control of a land you don't control.": a different land for each age counter, gained for good
    /// (Herald of Leshrac's rulings).
    GainControlOfALandYouDontControl,
    /// "Cumulative upkeep--Have an opponent create a [token].": one for each age counter, each by an opponent chosen separately
    /// (Varchild's War-Riders's ruling). The card file lists the token in its `EXTRA`.
    AnOpponentCreates(&'static CardDef),
}

const CUMULATIVE: &str = "Cumulative upkeep: it gets an age counter, and the cost is paid once for each";

/// "Pay [mana and life], or sacrifice it" for a cost the prompt shows whole, its `{cost}` already multiplied.
pub const PAY: Question = Question::new("CumulativeUpkeep", "pay {cost}, or sacrifice {subject}?", CUMULATIVE, "Pay {cost}", "Sacrifice it").no_default();

const SACRIFICE: Question = Question::new(
    "CumulativeUpkeepSacrifice",
    "sacrifice a permanent for each age counter, or sacrifice {subject}?",
    CUMULATIVE,
    "Sacrifice the permanents",
    "Sacrifice it",
)
.no_default();

const COUNTER_ON_THIS: Question = Question::new(
    "CumulativeUpkeepCounters",
    "put a -1/-1 counter on {subject} for each age counter, or sacrifice it?",
    CUMULATIVE,
    "Put the counters",
    "Sacrifice it",
)
.no_default();

const COUNTER_ON_OPPOSING: Question = Question::new(
    "CumulativeUpkeepCounters",
    "put a +1/+1 counter on a creature an opponent controls for each age counter on {source}, or sacrifice it?",
    CUMULATIVE,
    "Put the counters",
    "Sacrifice it",
)
.no_default();

const LIFE_FOR_OPPONENTS: Question = Question::new(
    "CumulativeUpkeepLife",
    "have an opponent gain life for each age counter on {source}, or sacrifice it?",
    CUMULATIVE,
    "Have them gain life",
    "Sacrifice it",
)
.no_default();

const BOTTOM_OF_LIBRARY: Question = Question::new(
    "CumulativeUpkeepLibrary",
    "put two cards from a single graveyard on the bottom of their owner's library for each age counter on {source}, or sacrifice it?",
    CUMULATIVE,
    "Put the cards",
    "Sacrifice it",
)
.no_default();

const ADD_MANA: Question =
    Question::new("CumulativeUpkeepMana", "add the mana for each age counter on {source}, or sacrifice it?", CUMULATIVE, "Add the mana", "Sacrifice it").no_default();

const FLIP: Question =
    Question::new("CumulativeUpkeepFlip", "flip a coin for each age counter on {source}, or sacrifice it?", CUMULATIVE, "Flip the coins", "Sacrifice it").no_default();

const DRAW: Question =
    Question::new("CumulativeUpkeepDraw", "draw a card for each age counter on {source}, or sacrifice it?", CUMULATIVE, "Draw the cards", "Sacrifice it").no_default();

const EXILE_TOP: Question = Question::new(
    "CumulativeUpkeepExile",
    "exile the top card of your library for each age counter on {subject}, or sacrifice it?",
    CUMULATIVE,
    "Exile the cards",
    "Sacrifice it",
)
.no_default();

const DISCARD: Question =
    Question::new("CumulativeUpkeepDiscard", "discard a card for each age counter on {subject}, or sacrifice it?", CUMULATIVE, "Discard the cards", "Sacrifice it")
        .no_default();

const GAIN_LANDS: Question = Question::new(
    "CumulativeUpkeepLands",
    "gain control of a land you don't control for each age counter on {source}, or sacrifice it?",
    CUMULATIVE,
    "Gain control of the lands",
    "Sacrifice it",
)
.no_default();

const TOKENS_FOR_OPPONENTS: Question = Question::new(
    "CumulativeUpkeepTokens",
    "have an opponent create a token for each age counter on {source}, or sacrifice it?",
    CUMULATIVE,
    "Have them create the tokens",
    "Sacrifice it",
)
.no_default();

/// The creatures of the opponents of `payer` that a +1/+1 counter can be put on: a creature one of them controls, except one
/// that can't have counters put on it, since a cost that puts counters on a creature can't be paid while they can't be (CR
/// 101.2, 118.3; Solemnity's ruling).
fn opposing_creatures(g: &dyn Game, payer: PlayerId) -> Vec<ObjectId> {
    let opponents: Vec<PlayerId> = g.state().opponents(payer).collect();
    let creatures = g.state().battlefield().iter().copied();
    creatures
        .filter(|&id| opponents.contains(&g.controller(id)) && g.chars(id).is(CardType::Creature))
        .filter(|&id| !g.counters_banned(id, g.controller(id), CounterKind::PlusOne))
        .collect()
}

/// The cards of `owner`'s graveyard but for those of `chosen`.
fn graveyard_but(g: &dyn Game, owner: PlayerId, chosen: &[ObjectId]) -> Vec<ObjectId> {
    g.state().graveyard_cards(owner).filter(|card| !chosen.contains(card)).collect()
}

/// Whether `age` payments of two cards from a single graveyard can all be made: each takes two cards of one graveyard, so a
/// graveyard of k cards gives k / 2 of them.
fn graveyards_cover(g: &dyn Game, age: u32) -> bool {
    g.state().seats().map(|p| g.state().graveyard_cards(p).count() as u32 / 2).sum::<u32>() >= age
}

/// The lands `payer` doesn't control and can gain control of: a cost that takes one can't be paid with a land whose control they
/// can't gain (CR 101.2, 118.3).
fn lands_to_gain(g: &dyn Game, payer: PlayerId) -> Vec<ObjectId> {
    let lands = g.state().battlefield().iter().copied();
    lands.filter(|&id| g.controller(id) != payer && g.chars(id).is(CardType::Land) && !g.cant_gain_control(payer, id)).collect()
}

/// A payment that `age` times has an opponent of the payer do something, each time an opponent chosen separately from those that
/// `can`: whether it was paid. `verb` and `amount` say what the chosen one will do, as hint text; `paid` has them all do it at
/// once, or says that it no longer can be done. An opponent who leaves the game (CR 800.4a) does nothing, and another is chosen.
fn by_opponents(
    g: &mut dyn Game,
    item: &StackItem,
    age: u32,
    question: &'static Question,
    can: &dyn Fn(&dyn Game, PlayerId) -> bool,
    (verb, amount): (&'static str, u32),
    paid: &mut dyn FnMut(&mut dyn Game, &[PlayerId]) -> Result<bool, Suspend>,
) -> Result<bool, Suspend> {
    let (payer, this) = (item.controller, item.object);
    let able = |g: &dyn Game| g.state().opponents(payer).filter(|&p| can(g, p)).collect::<Vec<_>>();
    // Paid zero times, with no age counter on it (Solemnity's ruling), the cost is always payable.
    if (age > 0 && able(g).is_empty()) || g.ask(payer, RequestKind::May { source: this, purpose: Purpose::Ask(question) })? != Answer::Yes {
        return Ok(false);
    }
    let mut opponents: Vec<PlayerId> = Vec::new();
    while g.state().in_game(payer) {
        let candidates = able(g);
        opponents.retain(|opponent| candidates.contains(opponent));
        if opponents.len() < age as usize {
            let chosen = match candidates.as_slice() {
                [only] => Some(*only),
                _ => choose::player(g, payer, this, candidates, verb, amount)?,
            };
            let Some(opponent) = chosen else { return Ok(false) };
            opponents.push(opponent);
        } else if paid(g, &opponents)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `pay` of the cost `of`, if there is one that fits; no payment, otherwise.
fn paid_if<T>(g: &mut dyn Game, of: Option<T>, pay: impl FnOnce(&mut dyn Game, T) -> Result<bool, Suspend>) -> Result<bool, Suspend> {
    of.map(|of| pay(g, of)).transpose().map(|paid| paid.unwrap_or(false))
}

/// Pays `payment` for `age` age counters, if the payer chooses to and can: whether it was paid. All of it or none (CR
/// 702.24a).
fn pay(g: &mut dyn Game, item: &StackItem, payment: Payment, age: u32) -> Result<bool, Suspend> {
    let (payer, this) = (item.controller, item.object);
    let may = |g: &mut dyn Game, question: &'static Question| Ok(matches!(g.ask(payer, RequestKind::May { source: this, purpose: Purpose::Ask(question) })?, Answer::Yes));
    let asker = g.item_asker(item, payer);
    match payment {
        // A total past what a count kept in a byte holds ({X}, hybrid Phyrexian symbols) is not offered (`ManaCost::times`).
        Payment::Mana(mana) => paid_if(g, mana.times(age), |g, total| g.may_pay_cumulative_upkeep(asker, this, Cost::mana(total), &PAY)),
        Payment::ManaAndLife(mana, life) => {
            let total = mana.times(age).map(|mana| (mana, u32::from(life) * age));
            paid_if(g, total, |g, (mana, life)| g.may_pay_cumulative_upkeep(asker, this, Cost::mana(mana).plus_life(life), &PAY))
        }
        Payment::Life(life) => g.may_pay(asker, this, Cost::pay_life(u32::from(life) * age), &PAY),
        Payment::Sacrifice(filter) => g.may_pay(asker, this, Cost::sacrifice(age, filter), &SACRIFICE),
        Payment::PutMinusOneMinusOneCounterOnThis => g.may_pay(asker, this, put_counters(CounterKind::MinusOne, age), &COUNTER_ON_THIS),
        Payment::PutPlusOnePlusOneCounterOnAnOpposingCreature => {
            // Paid zero times, with no age counter on it (Solemnity's ruling), the cost is always payable.
            if (age > 0 && opposing_creatures(g, payer).is_empty()) || !may(g, &COUNTER_ON_OPPOSING)? {
                return Ok(false);
            }
            // Every choice is made, then all of it is paid, or none of it (CR 702.24a). What leaves before then with a player who
            // leaves the game (CR 800.4a) gets no counter, and another creature is chosen.
            let mut placements: Vec<(ObjectId, CounterKind, i32)> = Vec::new();
            while g.state().in_game(payer) {
                let candidates = opposing_creatures(g, payer);
                placements.retain(|(creature, ..)| candidates.contains(creature));
                if placements.len() == age as usize {
                    if g.pay_counter_cost(payer, &placements) {
                        return Ok(true);
                    }
                    continue;
                }
                let purpose = Purpose::PutCounters(CounterKind::PlusOne, 1);
                let Some(creature) = choose::card_from(g, payer, this, purpose, candidates.clone(), candidates)? else { return Ok(false) };
                placements.push((creature, CounterKind::PlusOne, 1));
            }
            Ok(false)
        }
        Payment::OpponentGainsLife(life) => {
            let can = |g: &dyn Game, opponent| g.can_gain_life(opponent);
            by_opponents(g, item, age, &LIFE_FOR_OPPONENTS, &can, ("GainLife", u32::from(life)), &mut |g, gains| {
                let mut paid = false;
                g.one_event(&mut |g| {
                    paid = gains.iter().all(|&opponent| g.state().in_game(opponent) && can(g, opponent));
                    if paid {
                        g.together(&gains.iter().map(|&player| Together::Life { player, amount: i32::from(life) }).collect::<Vec<_>>());
                    }
                });
                Ok(paid)
            })
        }
        Payment::TwoCardsFromAGraveyardOnTheBottom => {
            if !graveyards_cover(g, age) || !may(g, &BOTTOM_OF_LIBRARY)? {
                return Ok(false);
            }
            // As above: the cards chosen of a player who leaves the game leave with them, and others are chosen.
            let mut parts: Vec<Vec<ObjectId>> = Vec::new();
            let there = |g: &dyn Game, card: ObjectId| g.state().zone(Zone::graveyard(g.obj(card).owner)).contains(&card);
            while g.state().in_game(payer) {
                parts.retain(|part| part.iter().all(|&card| there(g, card)));
                if parts.len() < age as usize {
                    let cards = parts.concat();
                    let owners: Vec<PlayerId> = g.state().seats().filter(|&p| graveyard_but(g, p, &cards).len() >= 2).collect();
                    let owner = match owners.as_slice() {
                        [only] => Some(*only),
                        _ => choose::player(g, payer, this, owners, "PutOnBottom", 2)?,
                    };
                    let Some(owner) = owner else { return Ok(false) };
                    let shown = graveyard_but(g, owner, &cards);
                    let chosen = choose::select(g, payer, this, Purpose::PutOnBottom, shown, select::cards(select::exactly(2)))?;
                    // None, where the graveyard's owner left the game as they were chosen.
                    if !chosen.is_empty() {
                        parts.push(library::ask_library_order(g, owner, this, &chosen, DestinationKind::LibraryBottom)?);
                    }
                    continue;
                }
                // Each part is paid in turn, in the order chosen (CR 702.24a).
                if g.pay_bottom_cost(payer, &parts) {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        Payment::AddMana(mana) => {
            if !may(g, &ADD_MANA)? {
                return Ok(false);
            }
            g.add_mana(payer, mana, age);
            Ok(true)
        }
        Payment::FlipACoin => {
            if !may(g, &FLIP)? {
                return Ok(false);
            }
            // Each is a cost paid in turn, and once the first flip is made all of them are (Karplusan Minotaur's ruling).
            for _ in 0..age {
                g.flip_coin(payer);
            }
            Ok(true)
        }
        Payment::DrawACard => {
            if (age > 0 && g.cant_draw(payer, age)) || !may(g, &DRAW)? {
                return Ok(false);
            }
            g.draw(payer, age);
            Ok(true)
        }
        Payment::ExileTheTopCardOfYourLibrary => g.may_pay(asker, this, library::exile_top_cost(age), &EXILE_TOP),
        Payment::DiscardACard => g.may_pay(asker, this, discard_cards(age), &DISCARD),
        Payment::GainControlOfALandYouDontControl => {
            if lands_to_gain(g, payer).len() < age as usize || !may(g, &GAIN_LANDS)? {
                return Ok(false);
            }
            // As above: a land that leaves with a player who leaves the game is no longer chosen, and another is.
            let mut lands: Vec<ObjectId> = Vec::new();
            while g.state().in_game(payer) {
                let mut candidates = lands_to_gain(g, payer);
                lands.retain(|land| candidates.contains(land));
                candidates.retain(|land| !lands.contains(land));
                let missing = age as usize - lands.len();
                if missing > candidates.len() {
                    return Ok(false);
                }
                if missing > 0 {
                    lands.extend(choose::select(g, payer, this, Purpose::Choose, candidates, select::cards(select::exactly(missing as u32)))?);
                    continue;
                }
                // Each is a cost paid in turn (Herald of Leshrac's ruling: "midway through paying the cost").
                for &land in &lands {
                    g.gain_control(this, land, payer, Duration::Indefinite);
                    g.end_sentence();
                }
                return Ok(true);
            }
            Ok(false)
        }
        Payment::AnOpponentCreates(token) => by_opponents(g, item, age, &TOKENS_FOR_OPPONENTS, &|_, _| true, ("CreateToken", 1), &mut |g, opponents| {
            let def = g.card_id(token);
            g.create_tokens_together(&opponents.iter().map(|&opponent| (def, opponent)).collect::<Vec<_>>())?;
            Ok(true)
        }),
    }
}

/// The ability's resolution (CR 702.24a): if the permanent is on the battlefield, an age counter is put on it, then its
/// controller pays `payment` for each age counter on it (counted now, CR 702.24b) or sacrifices it.
pub fn resolve(g: &mut dyn Game, item: &StackItem, payment: Payment) -> Result<(), Suspend> {
    let this = item.object;
    if !g.is_on_battlefield(this) || g.obj(this).became.is_some() {
        return Ok(());
    }
    g.add_counters(this, CounterKind::Age, 1);
    g.end_sentence();
    let age = g.obj(this).counters(CounterKind::Age).max(0) as u32;
    let paid = pay(g, item, payment, age)?;
    // Told before it is sacrificed, so that its own ability sees it not paid from the battlefield, and X is its age counters as it
    // last existed (CR 608.2h).
    g.cumulative_upkeep(this, item.controller, paid);
    if !paid {
        g.sacrifice(item.controller, &[this]);
    }
    Ok(())
}

/// "When a player doesn't pay this permanent's cumulative upkeep" (CR 603.2, 702.24a): once for each of its cumulative upkeep
/// abilities whose cost isn't paid, by choice or for want of the means. That player is the subject.
fn a_player_doesnt_pay_this(_: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    match *event {
        Event::CumulativeUpkeep { permanent, player, paid: false } if permanent == source => Fired::about(Target::Player(player)),
        _ => None,
    }
}

/// `a_player_doesnt_pay_this`. Heart of Bogardan and Thought Lash print it.
pub const A_PLAYER_DOESNT_PAY_THIS: Trigger = when(EventMask::CUMULATIVE_UPKEEP, a_player_doesnt_pay_this);

/// The triggered ability of cumulative upkeep, its effect `pay` being the card's `resolve` with its payment. Use
/// `cumulative_upkeep!`.
pub const fn ability(pay: Effect, text: &'static str) -> AbilityDef {
    triggered(crate::triggers::YOUR_UPKEEP, pay, text).keyword_family(KeywordFamily::CumulativeUpkeep)
}

/// Cumulative upkeep [cost] (CR 702.24a): `cumulative_upkeep!(payment, text)`; see the module.
#[macro_export]
macro_rules! cumulative_upkeep {
    ($payment:expr, $text:expr) => {{
        fn pay(g: &mut dyn $crate::cumulative_upkeep::api::Game, item: &$crate::cumulative_upkeep::api::StackItem) -> Result<(), $crate::cumulative_upkeep::api::Suspend> {
            $crate::cumulative_upkeep::resolve(g, item, $payment)
        }
        $crate::cumulative_upkeep::ability(pay, $text)
    }};
}
