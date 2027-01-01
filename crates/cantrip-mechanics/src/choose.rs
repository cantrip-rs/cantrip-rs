//! A player choosing as an effect resolves (CR 608.2d): a card, some cards, or a player, asked as the core's question and
//! answered as the thing chosen. The core checks every answer against its question before it is taken (a card that was
//! not offered, or a set its rule refuses, is refused and asked again), so a card's file reads the choice and nothing
//! else; what it does with "nothing to choose" is its own.
//!
//! **A choice of cards is `select`**, with a rule from `crate::select` ("up to two creature cards", "two cards with
//! different names"). The older functions below that take a list of eligible cards and a count (`card`, `cards`,
//! `card_from`, `cards_from`, `cards_from_kind`, `any_number_of`, `cards_within_total`) are kept for existing cards; new
//! cards use `select`.

use crate::players;
use crate::select::{total_mana_value_at_most, Count, Selection};
use cantrip_api::*;

/// Choose one non-target from candidates (CR 608.2d), with a label describing the choice. Backdraft and Gix's
/// Command use this when choosing a player or creature, respectively.
pub fn one_target(g: &mut dyn Game, player: PlayerId, source: ObjectId, candidates: Vec<Target>, label: &'static str) -> Result<Option<Target>, Suspend> {
    if candidates.is_empty() { return Ok(None) }
    let ask = RequestKind::ChooseTarget { source, purpose: Purpose::Choose, candidates, optional: false, least: 1, count: 1,
        any_number: false, label, slot_player: None, together: None, replacing: None, ability: None, obliged: None };
    Ok(match g.ask(player, ask)? { Answer::Targets(chosen) => chosen.first().copied(), _ => None })
}

/// "Choose any number of" `candidates` that are not targets (CR 608.2d: none, some or all), in the order chosen, with a label describing
/// the choice; nothing is asked when there are none. Time travel and Feather, Radiant Arbiter use it.
pub fn any_number_of_targets(g: &mut dyn Game, player: PlayerId, source: ObjectId, candidates: Vec<Target>, label: &'static str) -> Result<Vec<Target>, Suspend> {
    if candidates.is_empty() {
        return Ok(Vec::new());
    }
    let count = count_u32(candidates.len());
    let ask = RequestKind::ChooseTarget {
        source, purpose: Purpose::Choose, candidates, optional: true, least: 0, count, any_number: true, label,
        slot_player: None, together: None, replacing: None, ability: None, obliged: None,
    };
    Ok(match g.ask(player, ask)? { Answer::Targets(chosen) => chosen.to_vec(), _ => Vec::new() })
}

/// "Choose [cards]": the cards `rule` allows (`crate::select`: how many, of what quality, together how), chosen from among
/// `cards`, every one of which the player sees - a revealed hand, the cards looked at, a graveyard. Asked whenever there are
/// cards to show, even when none of them may be chosen (seeing them is part of the effect: Duress); a caller with nothing
/// to show asks nothing. The cards chosen come back in the order chosen; none when the choice is a discard or sacrifice the
/// player can't be made to make (CR 101.2), or of an exact count (`select::exactly`) there is no longer enough for, a player having
/// left the game as it was asked (CR 800.4a): "you may tap two ... If you do" is then not done (CR 118.3). With nobody gone, an
/// exact count the cards never had enough for takes as many as it can (CR 101.3, 609.3), so fewer cards may come back than it
/// names, or none ("return a green creature you control", with none); none of cards every player sees is not asked. An offer
/// ("you may ... If you do") therefore sees that there are enough before it is made.
///
/// A choice of what to put onto the battlefield (`Purpose::PutOntoBattlefield`) takes only cards that can enter under `player`'s
/// control (`select_entering`).
pub fn select(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose, cards: Vec<ObjectId>, rule: Selection) -> Result<Vec<ObjectId>, Suspend> {
    match purpose {
        Purpose::PutOntoBattlefield => select_entering(g, player, source, cards, rule, |_, _| player),
        _ => select_whether_or_not_it_can_enter(g, player, source, purpose, cards, rule),
    }
}

/// `select` of the cards one instruction has `player` put onto the battlefield, each under the control of the player `under`
/// names ("under its owner's control"): a card that can't enter (`Game::could_enter`) is an impossible option, which can't be
/// chosen (CR 608.2d): a land card with Worms of the Earth on the battlefield, a creature card in a graveyard with Grafdigger's
/// Cage, an Aura card with nothing to enchant (CR 303.4g; Genesis Ultimatum's ruling: "you can't choose to put it onto the
/// battlefield"; Dimensional Breach's: "If there are no cards that can be legally returned, then you can't pick one"). A choice
/// of so many is then of as many as can enter (CR 609.3). With none left, a choice among cards every player sees is not asked;
/// one among hidden cards still is, as it is when none fits (CR 400.2). Glyph of Reincarnation and Reincarnation have another
/// player control what enters.
pub fn select_entering(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    cards: Vec<ObjectId>,
    mut rule: Selection,
    under: impl Fn(&dyn Query, ObjectId) -> PlayerId,
) -> Result<Vec<ObjectId>, Suspend> {
    let open = |g: &dyn Game, rule: &Selection| {
        let none = Choice { chooser: player, source, candidates: &cards, selected: &[] };
        cantrip_api::select::judge(g, rule, &none).addable_cards(&none)
    };
    let fitting = open(&*g, &rule);
    let mut barred: Vec<ObjectId> = Vec::new();
    for &card in &fitting {
        let controller = under(&*g, card);
        if !g.could_enter(card, controller) {
            barred.push(card);
        }
    }
    if !barred.is_empty() {
        rule.among = Some(cards.iter().copied().filter(|&c| rule.listed_card(c) && !barred.contains(&c)).collect());
        if barred.len() == fitting.len() && !cards.iter().any(|&card| hidden_from_others(g, player, card)) {
            return Ok(Vec::new());
        }
    }
    select_whether_or_not_it_can_enter(g, player, source, Purpose::PutOntoBattlefield, cards, rule)
}

/// `select` without asking whether a card chosen to be put onto the battlefield can enter it, for a choice that is not itself
/// putting it there. Finding a card in a search isn't (CR 701.23), nor is a choice that an instruction of its own then acts on, "choose a
/// creature card. Put that card onto the battlefield" (CR 608.2c): the card chosen stays where it is if it can't enter (CR
/// 101.3; Animal Magnetism, Breach the Multiverse, Gruesome Menagerie). Nor does `Game::could_enter` judge a card put there face down
/// (CR 708.3; `Game::could_enter_face_down` does): Hide in Plain Sight and Tezzeret, Cruel Machinist ask of cards of any type, and one that
/// can't be cloaked stays where it is (CR 701.58f).
pub fn select_whether_or_not_it_can_enter(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose, cards: Vec<ObjectId>, rule: Selection) -> Result<Vec<ObjectId>, Suspend> {
    if cards.is_empty() {
        return Ok(Vec::new());
    }
    match g.ask(player, select_question(source, purpose, cards, rule))? {
        Answer::Cards(chosen) => Ok(chosen),
        _ => Ok(Vec::new()),
    }
}

/// "Put [`count`] of them onto the battlefield and the other[s] into your hand", one instruction that deals out `cards` (CR 608.2c-d):
/// those put onto the battlefield are cards that can enter (`select`). Where none of them can (basic land cards with Worms of the
/// Earth on the battlefield), the player still says which ones that was to happen to, as only the others go elsewhere: those stay where
/// they are (CR 101.3, 609.3; Worms of the Earth's ruling: "the land will stay where it is"). Troop of Ponies, Viewpoint
/// Synchronization and Selective Adaptation print it.
pub fn dealt_onto_the_battlefield(g: &mut dyn Game, player: PlayerId, source: ObjectId, cards: Vec<ObjectId>, count: u32) -> Result<Vec<ObjectId>, Suspend> {
    let rule = Selection::new(Count::Exactly(count));
    let mut some_can = false;
    for &card in &cards {
        some_can = some_can || g.could_enter(card, player);
    }
    match some_can {
        true => select(g, player, source, Purpose::PutOntoBattlefield, cards, rule),
        false => select_whether_or_not_it_can_enter(g, player, source, Purpose::PutOntoBattlefield, cards, rule),
    }
}

/// The question `select` asks, for a card written as explicit stages, which asks it with `Game::ask_then` (Duress).
pub fn select_question(source: ObjectId, purpose: Purpose, cards: Vec<ObjectId>, rule: Selection) -> RequestKind {
    RequestKind::ChooseCards { source, purpose, cards, rule: Box::new(rule) }
}

/// The count an older choice of `count` (or up to `count`) of `eligible` asks: no more than there are eligible cards.
fn listed_count(eligible: &[ObjectId], count: u32, up_to: bool) -> Count {
    let count = count.min(count_u32(eligible.len()));
    if up_to { Count::UpTo(count) } else { Count::Exactly(count) }
}

/// `count` of `eligible` (or up to `count` with `up_to`), chosen from among `shown`, every one of which the player sees:
/// Aesir Escape Valhalla shows the whole graveyard and lets only its permanent cards be chosen. Nothing is asked when
/// nothing is eligible, but for an "up to" choice over a hand or a library's cards (`none_eligible`, CR 400.2). Fewer than
/// `count` come back only when fewer were eligible, or when the choice is a discard or
/// sacrifice the player can't be made to make (CR 101.2). Kept for existing cards; new cards use `select`.
pub fn cards_from(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    purpose: Purpose,
    shown: Vec<ObjectId>,
    eligible: Vec<ObjectId>,
    count: u32,
    up_to: bool,
) -> Result<Vec<ObjectId>, Suspend> {
    cards_from_kind(g, player, source, purpose, "", shown, eligible, count, up_to)
}

/// `cards_from` for a choice the asking card words with more than "card": `kind` is its own filter ("nonland", "artifact or
/// creature"), which the question says to the chooser. Elite Spellbinder and Tidehollow Sculler print "a nonland card".
/// Kept for existing cards; new cards use `select`.
pub fn cards_from_kind(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    purpose: Purpose,
    kind: &'static str,
    shown: Vec<ObjectId>,
    eligible: Vec<ObjectId>,
    count: u32,
    up_to: bool,
) -> Result<Vec<ObjectId>, Suspend> {
    if count == 0 {
        return Ok(Vec::new());
    }
    if eligible.is_empty() {
        return none_eligible(g, player, source, purpose, kind, shown, Count::UpTo(count), up_to);
    }
    let rule = Selection::listed(listed_count(&eligible, count, up_to), &shown, eligible).called(kind).or_fewer();
    select(g, player, source, purpose, shown, rule)
}

/// A choice with nothing `shown` that may be chosen. An optional one (`up_to`) over a card hidden from another player - in a
/// hand, among the cards looked at in a library, exiled face down (`hidden_from_others`) - is asked all the same, and nothing
/// can be chosen: the other seats see a seat being asked, so asking only when such a card is there would tell them it is (CR
/// 400.2, 406.3). A choice that must be made, or one over public cards only, asks nothing: what it does shows the same.
fn none_eligible(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    purpose: Purpose,
    kind: &'static str,
    shown: Vec<ObjectId>,
    count: Count,
    up_to: bool,
) -> Result<Vec<ObjectId>, Suspend> {
    if !up_to || !shown.iter().any(|&card| hidden_from_others(g, player, card)) {
        return Ok(Vec::new());
    }
    let rule = Selection::listed(count, &shown, Vec::new()).called(kind);
    select(g, player, source, purpose, shown, rule)
}

/// "For each card type, you may [do something with] a card of that type from among" `shown` (CR 205.2a, 608.2d): one question per
/// card type that some card not yet chosen has, up to one card each, in the order of `CardType::ALL`. A card is counted as only
/// one of its types, so an artifact creature chosen for artifact is no longer there to be the creature. The cards chosen, in
/// the order chosen; nothing is asked when no card has a type left. Atraxa, Grand Unifier and Portent of Calamity print it
/// of the cards they reveal and Grime Gorger of a graveyard, so a type none of them has is seen by every player and asks nothing.
pub fn one_of_each_card_type(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose, shown: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    let mut chosen: Vec<ObjectId> = Vec::new();
    for t in CardType::ALL {
        let eligible: Vec<ObjectId> = shown.iter().copied().filter(|&c| !chosen.contains(&c) && g.chars(c).is(t)).collect();
        if eligible.is_empty() {
            continue;
        }
        chosen.extend(cards_from(g, player, source, purpose, shown.to_vec(), eligible, 1, true)?);
    }
    Ok(chosen)
}

/// "A creature card and/or a land card" from among `shown` (CR 205.2a, 608.2d): up to one creature card and up to one land card, both
/// chosen with every card in view before either moves. A card that is both (Dryad Arbor) can be the creature or the land but not
/// both, so the land is chosen from the rest. The cards chosen, the creature first; nothing is asked of `shown` without a card.
/// Michelangelo, Improviser (from the hand), In the Presence of Ages (revealed), Ojer Kaslem (revealed) and Sludge Titan (milled)
/// print it.
pub fn a_creature_card_and_or_a_land_card(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose, shown: Vec<ObjectId>) -> Result<Vec<ObjectId>, Suspend> {
    let creature = crate::select::creature_cards(crate::select::up_to(1));
    a_card_and_or_a_card(g, player, source, purpose, shown, creature, crate::select::land_cards(crate::select::up_to(1)))
}

/// "A [first] card and/or a [second] card" from among `shown` (CR 608.2d): what each rule allows, both chosen with every card in
/// view before either moves. A card that is both can be the one or the other but not both, so the second is chosen from the
/// rest. The cards chosen, the first kind first. Eivor, Wolf-Kissed (a Saga card and/or a land card) prints it, and
/// `a_creature_card_and_or_a_land_card` is it for those two.
pub fn a_card_and_or_a_card(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    purpose: Purpose,
    shown: Vec<ObjectId>,
    first: Selection,
    second: Selection,
) -> Result<Vec<ObjectId>, Suspend> {
    let mut chosen = select(g, player, source, purpose, shown.clone(), first)?;
    let rest: Vec<ObjectId> = shown.into_iter().filter(|card| !chosen.contains(card)).collect();
    chosen.extend(select(g, player, source, purpose, rest, second)?);
    Ok(chosen)
}

/// "Any number of" `eligible` (CR 608.2d: none, some or all), chosen from among `shown`, every one of which the player sees,
/// the choice worded as the card words it (`kind`, empty for "card"). Nothing is asked when nothing is eligible, but over a
/// hand or a library's cards (`none_eligible`, CR 400.2). Kept for existing cards; new cards use `select` with
/// `select::ANY_NUMBER`.
pub fn any_number_of(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    purpose: Purpose,
    kind: &'static str,
    shown: Vec<ObjectId>,
    eligible: Vec<ObjectId>,
) -> Result<Vec<ObjectId>, Suspend> {
    if eligible.is_empty() {
        return none_eligible(g, player, source, purpose, kind, shown, crate::select::ANY_NUMBER, true);
    }
    let rule = Selection::listed(crate::select::ANY_NUMBER, &shown, eligible).called(kind);
    select(g, player, source, purpose, shown, rule)
}

/// Up to `count` of `eligible` "with total mana value `most` or less" (CR 202.3, `select::total_mana_value_at_most`), chosen
/// from among `shown`. A card worth more than `most` by itself is not eligible; the core refuses a choice whose total is too
/// much. Nothing is asked when nothing is eligible, but over a hand or a library's cards (`none_eligible`, CR 400.2).
/// Michelangelo's Technique (up to two, 6), Lively Dirge (up to two, 4)
/// and Ao, the Dawn Sky (any number, 4) print it. Kept for existing cards; new cards use `select` with that part.
pub fn cards_within_total(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    purpose: Purpose,
    kind: &'static str,
    shown: Vec<ObjectId>,
    eligible: Vec<ObjectId>,
    count: u32,
    most: u32,
) -> Result<Vec<ObjectId>, Suspend> {
    let eligible: Vec<ObjectId> = eligible.into_iter().filter(|&c| g.mana_value(c) <= most).collect();
    if count == 0 {
        return Ok(Vec::new());
    }
    if eligible.is_empty() {
        return none_eligible(g, player, source, purpose, kind, shown, Count::UpTo(count), true);
    }
    let rule = Selection::listed(listed_count(&eligible, count, true), &shown, eligible).called(kind).with(total_mana_value_at_most(most));
    select(g, player, source, purpose, shown, rule)
}

/// `count` of `among` (or up to `count` with `up_to`), all of them shown: `cards_from` with nothing shown but what may be
/// chosen. Kept for existing cards; new cards use `select`.
pub fn cards(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose, among: Vec<ObjectId>, count: u32, up_to: bool) -> Result<Vec<ObjectId>, Suspend> {
    cards_from(g, player, source, purpose, among.clone(), among, count, up_to)
}

/// One of `among`, asked even when the choice is forced: none only when `among` is empty, or when the choice is a discard
/// or sacrifice the player can't be made to make (CR 101.2). Kept for existing cards; new cards use `select`.
pub fn card(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose, among: Vec<ObjectId>) -> Result<Option<ObjectId>, Suspend> {
    Ok(cards(g, player, source, purpose, among, 1, false)?.first().copied())
}

/// One of `eligible`, chosen from among `shown`: `card` for a choice made in view of cards that may not be chosen. Kept for
/// existing cards; new cards use `select`.
pub fn card_from(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose, shown: Vec<ObjectId>, eligible: Vec<ObjectId>) -> Result<Option<ObjectId>, Suspend> {
    Ok(cards_from(g, player, source, purpose, shown, eligible, 1, false)?.first().copied())
}

/// "An opponent" of an effect that names no opponent of its own: which one is the controller's choice as the effect applies
/// (CR 608.2d), without targeting, asked only when they have more than one; none when they have no opponent left (CR 800.4a).
/// `verb` and `amount` say what the chosen player will do, as in `player`. Baleful Mastery (who draws), Wishclaw
/// Talisman (who gains control), Gollum, Scheming Guide (who guesses), Devastating Mastery (who returns permanents), Callous Oppressor
/// (who names the type) and Bend or Break (who chooses a pile, for each player) use it; `opponent_chooses` asks a choice among cards.
pub fn an_opponent(g: &mut dyn Game, controller: PlayerId, source: ObjectId, verb: &'static str, amount: u32) -> Result<Option<PlayerId>, Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(controller).collect();
    match opponents.len() {
        0 => Ok(None),
        1 => Ok(Some(opponents[0])),
        _ => player(g, controller, source, opponents, verb, amount),
    }
}

/// "An opponent chooses `count` of them": the spell or ability's controller says which opponent chooses - the effect names no
/// opponent of its own, so which one it is is a choice it leaves to them as it applies (CR 608.2d), asked only when they
/// have more than one - and that opponent names `count` of `cards` (all of them when there are no more), every one of which
/// they see, the question captioned by `purpose` (what becomes of the cards chosen). Nothing is asked when the choice is
/// forced, and nothing comes back for no cards at all or for a controller with no opponent. Turtles Forever (two) prints it; `opponent_chooses_one` is Karn, Scion of Urza's and Extrapolate the
/// Impossible's. What is then done with the cards chosen is another instruction, so a card that can't be put onto the battlefield may
/// be chosen for it (`select_whether_or_not_it_can_enter`).
pub fn opponent_chooses(g: &mut dyn Game, controller: PlayerId, source: ObjectId, purpose: Purpose, cards: Vec<ObjectId>, count: u32) -> Result<Vec<ObjectId>, Suspend> {
    if cards.len() <= count as usize {
        return Ok(cards);
    }
    let Some(chooser) = an_opponent_to_choose(g, controller, source)? else { return Ok(Vec::new()) };
    let rule = Selection::new(Count::Exactly(count)).or_fewer();
    select_whether_or_not_it_can_enter(g, chooser, source, purpose, cards, rule)
}

/// The opponent who makes the choice of "an opponent chooses [cards]", for one who makes several: `controller` says which
/// (CR 608.2d), asked only when they have more than one; none for a controller with no opponent. `opponent_chooses` asks one choice
/// of them; Guided Passage's opponent chooses a card of each of three kinds.
pub fn an_opponent_to_choose(g: &mut dyn Game, controller: PlayerId, source: ObjectId) -> Result<Option<PlayerId>, Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(controller).collect();
    match opponents.len() {
        0 | 1 => Ok(opponents.first().copied()),
        _ => player(g, controller, source, opponents, "ChooseRevealedCard", 0),
    }
}

/// "An opponent chooses one of them" (`opponent_chooses`): the one card, taken without asking when it is the only one.
/// Karn, Scion of Urza, Extrapolate the Impossible and Emergent Ultimatum print it.
pub fn opponent_chooses_one(g: &mut dyn Game, controller: PlayerId, source: ObjectId, purpose: Purpose, cards: Vec<ObjectId>) -> Result<Option<ObjectId>, Suspend> {
    Ok(opponent_chooses(g, controller, source, purpose, cards, 1)?.first().copied())
}

/// A player of `candidates`, chosen without targeting (CR 608.2d, 614.12a), asked even when the choice is forced; none
/// only when there are no candidates. `verb` and `amount` say what the chosen player will do, as hint text.
pub fn player(g: &mut dyn Game, chooser: PlayerId, source: ObjectId, candidates: Vec<PlayerId>, verb: &'static str, amount: u32) -> Result<Option<PlayerId>, Suspend> {
    if candidates.is_empty() {
        return Ok(None);
    }
    ask_player(g, chooser, RequestKind::ChoosePlayer { source, candidates, verb, amount, subject: None })
}

/// `player`, for a choice about one object: the question names `subject` ("gains control of {subject}"), so the chooser sees
/// what the chosen player gets. Dack Fayden, Helping Hand and Discerning Financier print it (verb "GainControlOf").
pub fn player_about(g: &mut dyn Game, chooser: PlayerId, source: ObjectId, candidates: Vec<PlayerId>, verb: &'static str, subject: ObjectId) -> Result<Option<PlayerId>, Suspend> {
    if candidates.is_empty() {
        return Ok(None);
    }
    ask_player(g, chooser, RequestKind::ChoosePlayer { source, candidates, verb, amount: 0, subject: Some(subject) })
}

fn ask_player(g: &mut dyn Game, chooser: PlayerId, ask: RequestKind) -> Result<Option<PlayerId>, Suspend> {
    match g.ask(chooser, ask)? {
        Answer::Player(p) => Ok(Some(p)),
        _ => Ok(None),
    }
}

/// "As this creature enters, choose a player" (CR 614.12a): its controller chooses among every player still in the game, themselves
/// included, before anyone receives priority; remembered as the permanent's chosen player (`Entering::chosen_player`). `verb` says what
/// the choice does, as hint text. True-Name Nemesis and Saskia the Unyielding print it.
pub fn a_player_as_enters(g: &mut dyn Game, entering: &mut Entering, verb: &'static str) -> Result<(), Suspend> {
    let candidates = g.state().apnap().collect();
    entering.chosen_player = player(g, entering.controller, entering.object, candidates, verb, 0)?;
    Ok(())
}

/// "As this permanent enters, choose two players" (CR 614.12a, 607.2d): its controller chooses two different players of those still
/// in the game, themselves among them if they like, and they are remembered as the permanent's chosen pair
/// (`Entering::chosen_player_pair`). With one player left there is no second to choose, and no pair. `verb` says what the choice
/// does, as hint text. Bitter Feud and Sower of Discord print it.
pub fn two_players_as_enters(g: &mut dyn Game, entering: &mut Entering, verb: &'static str) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let Some(first) = player(g, entering.controller, entering.object, players.clone(), verb, 0)? else { return Ok(()) };
    let others = players.into_iter().filter(|&p| p != first).collect();
    if let Some(second) = player(g, entering.controller, entering.object, others, verb, 0)? {
        entering.chosen_player_pair = Some([first, second]);
    }
    Ok(())
}

/// "As this creature enters, secretly choose an opponent." (CR 614.12a, 607.2d): chosen by the player it enters under, who alone is
/// shown the choice until it is revealed as a cost. Guardian Archon and Emissary of Grudges print it.
pub fn secretly_choose_an_opponent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let opponents = g.state().opponents(entering.controller).collect();
    entering.secret_player =
        players::unannounced(g, |g| player(g, entering.controller, entering.object, opponents, "is the chosen player", 0))?;
    Ok(())
}

/// "As this permanent enters, choose an opponent" (CR 614.12a, 608.2d): asked of the entering permanent's controller and
/// remembered as the permanent's chosen player (`Entering::chosen_player`), for the damage dealt to that player at the beginning
/// of their upkeep. Black Vise and The Rack print it.
pub fn opponent_as_enters_to_take_upkeep_damage(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let candidates = g.state().opponents(entering.controller).collect();
    if let Some(chosen) =
        player(g, entering.controller, entering.object, candidates, "takes damage at the beginning of their upkeep", 0)?
    {
        entering.chosen_player = Some(chosen);
    }
    Ok(())
}

/// "This permanent enters under the control of an opponent of your choice" (CR 614.12a, 616.1b) as `CardDef::enters_under`: the
/// player it would enter under chooses, before every other choice of how it enters. With no opponent left it enters under them.
/// Captive Audience, Pendant of Prosperity and Xantcha, Sleeper Agent print it.
pub fn enters_under_an_opponent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let candidates = g.state().opponents(entering.controller).collect();
    if let Some(chosen) = player(g, entering.controller, entering.object, candidates, "controls it", 0)? {
        entering.controller = chosen;
    }
    Ok(())
}

/// One of the labelled options `modes`, by index (a pile, a mode, "tap or untap"), asked even when the choice is forced.
pub fn one_of(g: &mut dyn Game, player: PlayerId, source: ObjectId, mut modes: Vec<Label>) -> Result<u8, Suspend> {
    if modes.iter().any(|label| matches!(label, Label::Card(..) | Label::Option(..))) {
        let words = g.words(source);
        if !words.is_printed() {
            for label in &mut modes {
                *label = match *label {
                    Label::Card(card, index) => Label::Card(card, index).with_words(words),
                    Label::Option(card, index) => Label::Option(card, index).with_words(words),
                    _ => continue,
                };
            }
        }
    }
    one_of_captured(g, player, source, modes)
}

/// "Roll two d[`sides`] and choose one result" (CR 706.2, 608.2d): the chosen result, then the other one. They are the results after every
/// modifier, below zero ones too, and two equal ones leave nothing to choose. None if no two dice were rolled. Grave Endeavor, Reckless
/// Endeavor, Valiant Endeavor and Wild Endeavor print it.
pub fn one_result_of_two_dice(g: &mut dyn Game, item: &StackItem, sides: u32) -> Result<Option<[i32; 2]>, Suspend> {
    let rolls = g.roll_dice(item.controller, sides, 2);
    let &[first, second] = &rolls[..] else { return Ok(None) };
    let (first, second) = (first.result, second.result);
    if first == second {
        return Ok(Some([first, second]));
    }
    let labels = [first, second].map(|result| Label::DieResult { result, cost: None }).to_vec();
    Ok(Some(if one_of(g, item.controller, item.object, labels)? == 0 { [first, second] } else { [second, first] }))
}

/// "Choose a counter on [a permanent]" (CR 122.1, 608.2d) as the ability resolves: one of `kinds`, chosen by the ability's controller; not
/// asked when there is only one, and none when there is no counter to choose. Aven Courier and Ichormoon Gauntlet print it.
pub fn counter_kind(g: &mut dyn Game, item: &StackItem, kinds: &[CounterKind]) -> Result<Option<CounterKind>, Suspend> {
    match kinds {
        [] | [_] => Ok(kinds.first().copied()),
        _ => {
            let labels: Vec<Label> = kinds.iter().map(|&kind| Label::Counter(kind)).collect();
            Ok(Some(kinds[one_of(g, item.controller, item.object, labels)? as usize]))
        }
    }
}

/// The labels already carry the text offering them. In particular an entry
/// whose new text is printed must not recapture its underlying object's words.
pub fn one_of_captured(g: &mut dyn Game, player: PlayerId, source: ObjectId, modes: Vec<Label>) -> Result<u8, Suspend> {
    let eligible = (0..modes.len() as u8).collect();
    let ask = RequestKind::ChooseModes { source, modes, eligible, count: 1, at_most: 0, affordable: Vec::new(), additional_cost: false, repeat: false, pawprints: Vec::new() };
    match g.ask(player, ask)? {
        Answer::Modes(chosen) => Ok(chosen.first().copied().unwrap_or(0)),
        _ => Ok(0),
    }
}

/// "Separate [these] into two piles" (CR 700.3a): `separator` chooses the cards of the first pile and the rest are the second,
/// so either pile may be empty (CR 700.3d); the two piles come back in that order. Nothing is asked when there is
/// nothing to separate, or when no player is there to separate (the caller's whole pile stays second). Fact or Fiction and
/// Liliana of the Veil print it.
pub fn separate(g: &mut dyn Game, separator: Option<PlayerId>, source: ObjectId, cards: Vec<ObjectId>) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    let Some(separator) = separator else { return Ok((Vec::new(), cards)) };
    let first = select(g, separator, source, Purpose::SeparatePiles, cards.clone(), crate::select::cards(crate::select::ANY_NUMBER))?;
    let second = cards.into_iter().filter(|id| !first.contains(id)).collect();
    Ok((first, second))
}

/// "Choose a pile" during resolution (CR 608.2d, 700.3b-d): name both piles and whether each is empty. Return the chosen
/// pile first and the other second. Fact or Fiction and Liliana of the Veil print it.
pub fn pile(g: &mut dyn Game, chooser: PlayerId, source: ObjectId, first: Vec<ObjectId>, second: Vec<ObjectId>) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    let piles = vec![Label::Pile { first: true, cards: first.clone() }, Label::Pile { first: false, cards: second.clone() }];
    Ok(if one_of(g, chooser, source, piles)? == 1 { (second, first) } else { (first, second) })
}

/// The creatures `player` controls, to separate into piles (CR 700.3): Do or Die, Stand or Fall and Make an Example.
pub fn creatures_of(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).collect()
}

/// "Separate all creatures [`player`] controls into two piles", that player then choosing a pile (CR 700.3, 608.2c-d): the
/// resolving spell's or ability's controller separates. The chosen pile first and the other second, either possibly empty (CR
/// 700.3d), the creatures staying the objects they are (CR 700.3b); a player with no creature is asked nothing. Do or Die (the
/// chosen pile is destroyed) and Stand or Fall (only the chosen pile can block) print it.
pub fn you_separate_the_creatures_of(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    let creatures = creatures_of(g, player);
    if creatures.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let (first, second) = separate(g, Some(item.controller), item.object, creatures)?;
    pile(g, player, item.object, first, second)
}

/// "Reveal the top `N` cards of your library and separate them into two piles. [You separate them / An opponent separates those
/// cards.] [An opponent chooses one of those piles / You choose one pile.] Put that pile into your hand and the other into your
/// graveyard" as one effect (CR 701.20a, 700.3, 608.2c-d): the cards are revealed to every player; the opponent, chosen as it
/// resolves and not targeted (CR 115.10a), is the one who separates when `YOU_SEPARATE` is false and the one who chooses the pile
/// when it is true, the controller doing the other; either pile may be empty (CR 700.3c-d). A library with fewer cards shows what it
/// has (CR 609.3). The chosen pile goes to the hand, then the other to the graveyard, each card seen by all as it moves. Returns
/// how many cards were put into a graveyard (not those a replacement put elsewhere). Fact or Fiction (an opponent separates) and Intrude on the Mind (you separate) print it.
pub fn reveal_top_cards_two_piles_one_to_hand_other_to_graveyard<const N: usize, const YOU_SEPARATE: bool>(g: &mut dyn Game, item: &StackItem) -> Result<u32, Suspend> {
    reveal_top_count_two_piles_one_to_hand_other_to_graveyard(g, item, N, YOU_SEPARATE)
}

/// `reveal_top_cards_two_piles_one_to_hand_other_to_graveyard` for a number of cards known only as the effect resolves. Epiphany at
/// the Drownyard (X plus one, you separate) and Sphinx of Clear Skies (domain, an opponent separates) print it.
pub fn reveal_top_count_two_piles_one_to_hand_other_to_graveyard(g: &mut dyn Game, item: &StackItem, count: usize, you_separate: bool) -> Result<u32, Suspend> {
    let you = item.controller;
    let revealed = crate::top_of_library(g, you, count);
    if revealed.is_empty() {
        return Ok(0);
    }
    g.reveal(you, &revealed);
    let (keep, rest) = if you_separate {
        you_separate_an_opponent_chooses(g, item, revealed, "chooses which of the two piles you put into your hand; the other goes into your graveyard")?
    } else {
        an_opponent_separates_you_choose(g, item, revealed)?
    };
    // Two actions in the order written (CR 608.2c): one pile into the hand, then the other into the graveyard, each pile
    // together (CR 608.2f) and still revealed as it moves (CR 701.20a, 603.10a).
    g.return_to_hand_revealed(&keep);
    let moves: Vec<(ObjectId, Zone)> = rest.iter().map(|&c| (c, Zone::graveyard(g.obj(c).owner))).collect();
    // "Put into your graveyard this way" counts only the cards that arrived there, not those a replacement sent elsewhere
    // (CR 614.6).
    let moved = g.move_together_revealed(&moves, MoveReason::Other);
    Ok(moved.into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Graveyard)).count() as u32)
}

/// "Separate [these cards] into two piles. An opponent chooses one of those piles" (CR 700.3, 608.2c-d): the controller chooses
/// which opponent as the effect resolves, without targeting (CR 115.10a), then separates the cards, and that opponent chooses a
/// pile, either of which may be empty (CR 700.3d). The chosen pile comes back first and the other second; both are empty, nobody
/// being asked, with no card to separate or no opponent left. `verb` says what the opponent will do. Steam Augury (one pile to the
/// hand), Truth or Tale (one card of the pile) and Split the Spoils (cards exiled from the graveyard) print it.
pub fn you_separate_an_opponent_chooses(g: &mut dyn Game, item: &StackItem, cards: Vec<ObjectId>, verb: &'static str) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = if cards.is_empty() { Vec::new() } else { g.state().opponents(you).collect() };
    let Some(opponent) = player(g, you, item.object, opponents, verb, 0)? else { return Ok((Vec::new(), Vec::new())) };
    let (first, second) = separate(g, Some(you), item.object, cards)?;
    pile(g, opponent, item.object, first, second)
}

/// "An opponent separates [these cards] into two piles", the controller then choosing a pile: `you_separate_an_opponent_chooses` with
/// the two parts exchanged. Fact or Fiction (one pile to the hand), Jace, Architect of Thought (the other to the bottom of the
/// library), Boneyard Parley (creature cards exiled from graveyards) and Brilliant Ultimatum (cards exiled, played from) print it.
pub fn an_opponent_separates_you_choose(g: &mut dyn Game, item: &StackItem, cards: Vec<ObjectId>) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = if cards.is_empty() { Vec::new() } else { g.state().opponents(you).collect() };
    let Some(opponent) = player(g, you, item.object, opponents, "SeparatePiles", cards.len() as u32)? else { return Ok((Vec::new(), Vec::new())) };
    let (first, second) = separate(g, Some(opponent), item.object, cards)?;
    pile(g, you, item.object, first, second)
}

/// "Look at [these] and separate them into a face-down pile and a face-up pile" (CR 700.3a): `separator` looks at the cards
/// and chooses those of the face-down pile, the rest being the face-up pile, so either pile may be empty (CR 700.3d); the two
/// piles come back in that order. Nothing is asked when there is nothing to separate. The face-up cards are then revealed to
/// every player (CR 701.20a, the glossary's "Face Up"), the face-down ones not: the card moves the face-up pile with the
/// `_revealed` verbs. Riddles in the Dark, Curator of Destinies
/// (a face-down and a face-up pile) and Fortune's Favor and Atris, Oracle of Half-Truths (an opponent separates) print it.
pub fn separate_face_down_and_face_up(g: &mut dyn Game, separator: PlayerId, source: ObjectId, cards: Vec<ObjectId>) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    let face_down = select(g, separator, source, Purpose::SeparateFaceDown, cards.clone(), crate::select::cards(crate::select::ANY_NUMBER))?;
    let face_up: Vec<ObjectId> = cards.into_iter().filter(|id| !face_down.contains(id)).collect();
    g.reveal(separator, &face_up);
    Ok((face_down, face_up))
}

/// "Choose one of the piles" of a face-down pile and a face-up pile during resolution (CR 608.2d, 700.3b-d): the chooser sees
/// what the face-up pile holds and how many cards the face-down pile does, not what they are. Returns the chosen pile first and
/// the other second. Riddles in the Dark, Curator of Destinies, Fortune's Favor and Atris, Oracle of Half-Truths print it.
pub fn face_down_or_face_up_pile(
    g: &mut dyn Game,
    chooser: PlayerId,
    source: ObjectId,
    face_down: Vec<ObjectId>,
    face_up: Vec<ObjectId>,
) -> Result<(Vec<ObjectId>, Vec<ObjectId>), Suspend> {
    let piles = vec![Label::FaceUpPile { cards: face_up.clone() }, Label::FaceDownPile { count: face_down.len() as u16 }];
    Ok(if one_of(g, chooser, source, piles)? == 1 { (face_down, face_up) } else { (face_up, face_down) })
}

/// "Look at the top `N` cards of your library and separate them into a face-down pile and a face-up pile. An opponent chooses one
/// of the piles. Put that pile into your hand and the other into your graveyard" (CR 700.3, 608.2c-d) as a whole ability effect:
/// the controller looks at the cards (a library with fewer shows what it has, CR 609.3) and chooses the face-down pile, the
/// rest being the face-up pile, either possibly empty; the opponent, chosen as it resolves and not targeted (CR 115.10a), sees
/// the face-up pile's cards and only how many the face-down one holds, and chooses a pile even if it is empty. The face-up pile
/// is public wherever it goes, the face-down pile never shown, even in the hand. The piles go to the hand, then the graveyard.
/// Riddles in the Dark (four) and Curator of Destinies (five) print it.
pub fn look_at_top_cards_separate_into_face_down_and_face_up_piles_opponent_chooses<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let top = crate::top_of_library(g, you, N);
    if top.is_empty() {
        return Ok(());
    }
    let (face_down, face_up) = separate_face_down_and_face_up(g, you, item.object, top)?;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let verb = "decides which of the two piles you put into your hand; the other goes into your graveyard";
    let Some(chooser) = player(g, you, item.object, opponents, verb, 0)? else { return Ok(()) };
    let (keep, rest) = face_down_or_face_up_pile(g, chooser, item.object, face_down, face_up.clone())?;
    if keep == face_up {
        g.return_to_hand_revealed(&keep);
    } else {
        g.return_to_hand(&keep);
    }
    g.put_into_graveyard(&rest);
    Ok(())
}

/// The face a card is cast as (CR 709.3, 716.3, 712.6a), chosen from `ways` (`Game::cast_ways_during_resolution`, narrowed to
/// the ones the effect allows: a mana value, a type), as the player puts it on the stack. Nothing is asked when there is one;
/// `None` when there is none. Uldaros Theorix, Beseech the Mirror and Bilbo, Thief in the Night print a restriction on the spell.
pub fn cast_way(g: &mut dyn Game, player: PlayerId, card: ObjectId, ways: Vec<CastWay>) -> Result<Option<CastWay>, Suspend> {
    match ways.len() {
        0 => Ok(None),
        1 => Ok(Some(ways[0])),
        _ => {
            let printed = g.obj(card).card;
            let faces = ways.iter().map(|w| w.label(printed, g.card(printed))).collect();
            Ok(Some(ways[one_of(g, player, card, faces)? as usize]))
        }
    }
}

/// "You may cast a spell from your hand [that `fits`] without paying its mana cost" as an effect resolves (CR 608.2g, 118.9):
/// the controller chooses a card in their hand with a way to cast it that `fits` the words (a mana value, a type of the spell the card would be cast as,
/// that would be cast, CR 709.3a, 716.3a), then the way if the card has several, and casts it for nothing. Asked whenever the
/// hand has a card, even one with no card that qualifies (CR 400.2, `cards_from_kind`); `kind` is how the question words the
/// card ("artifact", or "" for any). The spell cast, for an
/// effect that does something with "that spell" (Cmdr. Troi, Outgoing Empath copies it, CR 707.10), or nothing.
pub fn may_cast_from_hand_free_spell(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    kind: &'static str,
    fits: impl Fn(&mut dyn Game, ObjectId, &CastWay) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    let ways_of = |g: &mut dyn Game, card: ObjectId| -> Vec<CastWay> {
        let ways = g.cast_ways_during_resolution_by(card, player);
        ways.into_iter().filter(|w| fits(&mut *g, card, w)).collect()
    };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let mut eligible: Vec<ObjectId> = Vec::new();
    for &c in &hand {
        if !ways_of(&mut *g, c).is_empty() {
            eligible.push(c);
        }
    }
    let Some(&card) = cards_from_kind(g, player, source, Purpose::CastFree, kind, hand, eligible, 1, true)?.first() else {
        return Ok(None);
    };
    let ways = ways_of(&mut *g, card);
    let way = cast_way(g, player, card, ways)?.map(|w| w.way);
    let cast = g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), way, caster: Some(player), ..CastTerms::default() })?;
    Ok(cast.then(|| g.obj(card).became).flatten())
}

/// `may_cast_from_hand_free_spell` for an effect that does nothing with the spell cast: the card stays in hand when the player
/// declines or cannot cast it. Buster Sword, Brazen Bluff, Founding the Third Path, Lady Octopus, Inspired Inventor and Yue, the
/// Moon Spirit print it.
pub fn may_cast_from_hand_free(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    kind: &'static str,
    fits: impl Fn(&mut dyn Game, ObjectId, &CastWay) -> bool,
) -> Result<(), Suspend> {
    may_cast_from_hand_free_spell(g, player, source, kind, fits).map(|_| ())
}

/// "You may cast an instant or sorcery spell from your hand without paying its mana cost" (CR 118.9, 601.2b, 608.2g) as an effect
/// callback: `may_cast_from_hand_free` for a way to cast the card as an instant or sorcery. Wildfire Eternal and Oracle of Bones
/// print it.
pub fn may_cast_instant_or_sorcery_from_hand_free(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    may_cast_from_hand_free(g, you, item.object, "instant or sorcery spell", |g, card, way| {
        let c = g.chars_as_cast(card, way.way, you);
        c.is(CardType::Instant) || c.is(CardType::Sorcery)
    })
}

/// Whether `card` is hidden now from some player other than `player`, so that asking `player` about it only when it qualifies
/// would tell that player what it is: the other seats see a seat being asked (CR 400.2, 406.3). A card in a library, a hand or a
/// sideboard is, unless a reveal of it is in effect now (`Query::seen_by_all`, CR 701.20a: a revealed top card, a revealed
/// hand, an effect holding it revealed while it asks); so is a card exiled face down that a player in the game other than
/// `player` may not look at (`Obj::seen_by`, CR 406.3). A face-up card in a public zone is seen by all. A card revealed once
/// and no longer - a reveal that has ended - is hidden again, so a question about it is asked whatever it is. Only a card
/// every other player sees may go unasked when nothing can be done with it: it tells them nothing they don't see.
pub fn hidden_from_others(q: &dyn Query, player: PlayerId, card: ObjectId) -> bool {
    let obj = q.obj(card);
    if obj.zone.kind().is_hidden() {
        return !q.seen_by_all(card);
    }
    obj.face_down_card() && q.state().apnap().any(|p| p != player && obj.seen_by & (1 << p.0) == 0)
}

/// "You may cast `card` without paying its mana cost if the resulting spell's mana value is `most` or less" (CR 608.2g, 118.9,
/// 601.2b), as an effect resolves: the face picked when it has several, and cast for {0}; `source` is what the question names it
/// by and `purpose` how it words the answer. A card every player sees is asked about only when a face of it can be cast at that
/// mana value - a card in a library a reveal in effect shows every player too; one hidden from another player
/// (`hidden_from_others`: exiled face down, in a library unrevealed) is asked about whatever it
/// is, and a yes to one with no such face casts nothing, as a no does. Whether it was cast; a cast given up (CR 734.1) leaves the
/// card where it was. `player` casts it, who need not be the effect's controller ("that player discovers", Zoyowa's Justice):
/// they announce it, choose its targets and control it, and its ways are judged for them (CR 608.2g, 601.2, `CastTerms::caster`).
/// Discover ("cast or put into hand", `CastFoundOrHand`), Beseech the Mirror (face down) and Commander Spock ("cast ... if that
/// card is still on top of your library, draw", `CastFree`) print it.
pub fn may_cast_free_card(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    card: ObjectId,
    most: u32,
    purpose: Purpose,
) -> Result<bool, Suspend> {
    let ways: Vec<CastWay> = g.cast_ways_during_resolution_by(card, player).into_iter().filter(|w| u32::from(w.mana_value) <= most).collect();
    if (ways.is_empty() && !hidden_from_others(g, player, card)) || !crate::effects::ask_may(g, player, source, purpose)? {
        return Ok(false);
    }
    let Some(way) = cast_way(g, player, card, ways)? else { return Ok(false) };
    g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), way: Some(way.way), caster: Some(player), ..CastTerms::default() })
}

/// "You may cast any number of spells from among [these cards] without paying their mana costs" (CR 608.2g, 118.9): the
/// controller is offered the castable ones among `cards` one at a time, in the order they like, until they decline or none
/// is castable. Each is cast as the effect resolves, so it takes its face (when it has several) and its targets as any cast
/// does; a cast given up leaves the card where it was, to be offered again. A card is castable only while it is still
/// where it was (`could_cast_during_resolution` asks), so one already cast is not offered.
/// Etali, Primal Conqueror and Improvisation Capstone print it.
pub fn cast_any_number_free(g: &mut dyn Game, player: PlayerId, source: ObjectId, cards: &[ObjectId]) -> Result<(), Suspend> {
    cast_up_to_free(g, player, source, cards, usize::MAX)
}

/// "You may cast up to `most` spells from among [these cards] without paying their mana costs": as `cast_any_number_free`,
/// nothing more offered once `most` have been cast; a cast given up does not count. Doom Reigns Supreme and Plargg
/// and Nassari print it with two.
pub fn cast_up_to_free(g: &mut dyn Game, player: PlayerId, source: ObjectId, cards: &[ObjectId], most: usize) -> Result<(), Suspend> {
    cast_free_among(g, player, source, |_| cards.to_vec(), most)
}

/// "You may cast any number of spells from your hand without paying their mana costs" (CR 608.2g, 118.9): `cast_any_number_free` of the
/// cards in `player`'s hand as each cast is offered, so one that a cast put there (Fear of Isolation's additional cost) is offered next.
/// Aetherflux Conduit and The Great Synthesis print it.
pub fn cast_any_number_from_hand_free(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    cast_free_among(g, player, source, |g| g.hand_of(player).to_vec(), usize::MAX)
}

/// `cast_up_to_free` from among the cards `among` finds before each cast.
fn cast_free_among(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    among: impl Fn(&dyn Game) -> Vec<ObjectId>,
    most: usize,
) -> Result<(), Suspend> {
    let mut cast = 0;
    while cast < most {
        let cards = among(&*g);
        let castable: Vec<ObjectId> = cards.iter().copied().filter(|&c| g.could_cast_during_resolution_by(c, player)).collect();
        let chosen = cards_from(g, player, source, Purpose::CastFree, cards, castable, 1, true)?;
        let Some(&card) = chosen.first() else { return Ok(()) };
        g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), caster: Some(player), ..CastTerms::default() })?;
        if g.obj(card).became.is_some() {
            cast += 1;
        }
    }
    Ok(())
}

/// "You may cast any number of spells with total mana value `total` or less from among [these cards] without paying their mana
/// costs" (CR 608.2g, 118.9): `cast_any_number_free`, each spell within what the ones cast before it left of the total. A spell counts
/// for the mana value of the face it is cast as (CR 709.3a, 716.3a), an X in it being 0 (CR 107.3b), and a card is offered while one
/// of its faces fits. A cast given up (CR 734.1) counts for nothing, and the player may choose again. `terms` says what is cast (the
/// card, or a copy of it, CR 707.12), and `purpose` words the question, told what is left. Rod of Absorption (the cards) and
/// Uldaros Theorix (copies) print it.
pub fn cast_any_number_free_within(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    cards: Vec<ObjectId>,
    total: u32,
    terms: CastTerms,
    purpose: impl Fn(u32) -> Purpose,
) -> Result<(), Suspend> {
    let (mut found, mut left) = (cards, total);
    loop {
        let fitting = |g: &mut dyn Game, c: ObjectId| -> Vec<CastWay> {
            g.cast_ways_during_resolution_by(c, player).into_iter().filter(|w| w.mana_value <= left).collect()
        };
        let mut castable: Vec<ObjectId> = Vec::new();
        for &c in &found {
            if !fitting(&mut *g, c).is_empty() {
                castable.push(c);
            }
        }
        let Some(&card) = cards_from(g, player, source, purpose(left), found.clone(), castable, 1, true)?.first() else { return Ok(()) };
        // The face is chosen before the spell is put onto the stack (CR 709.3), asked only when there is a choice.
        let ways = fitting(&mut *g, card);
        let Some(way) = cast_way(g, player, card, ways)? else { return Ok(()) };
        if g.cast_during_resolution_as(card, CastTerms { instead: Some(ManaCost::ZERO), way: Some(way.way), caster: Some(player), ..terms })? {
            found.retain(|&c| c != card);
            left -= way.mana_value;
        }
    }
}

/// "You may cast up to `most` spells that `fits` from among [these cards]" as an effect resolves (CR 608.2g): the controller is
/// offered, one at a time, the cards among `cards` with a way to cast them that `fits` - judged by the face that would be the
/// spell (CR 709.3a, 716.3a), so an Adventure's instant half counts as an instant - then the way when the card has several, and
/// casts it on `terms` (the cost paid, what happens to it afterward) with that way and `player` as its caster. Nothing is asked
/// when nothing qualifies; a cast given up (CR 734.1) leaves the card where it was, does not count, and the player may redo it, cast another card or
/// decline (CR 734.2). `purpose` words the question. `fits` is told the card and the way, so a quality of the spell is asked of
/// the spell the card would be (`Game::chars_as_cast`, CR 601.3e: Boiling Rock Rioter's Ally spell). Lieutenant Nyota Uhura
/// (free, from among exiled cards) and Bilbo, Thief in the Night (paid, from a graveyard) print it.
pub fn cast_up_to_among(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    purpose: Purpose,
    cards: &[ObjectId],
    most: usize,
    terms: CastTerms,
    fits: impl Fn(&mut dyn Game, ObjectId, &CastWay) -> bool,
) -> Result<(), Suspend> {
    // Judged by its terms: with its costs paid, X announced, a ban some X lifts lets it be begun (CR 601.3a).
    let ways_of = |g: &mut dyn Game, card: ObjectId| -> Vec<CastWay> {
        let ways = g.cast_ways_during_resolution_as(card, CastTerms { caster: Some(player), ..terms });
        ways.into_iter().filter(|w| fits(&mut *g, card, w)).collect()
    };
    let mut cast = 0;
    while cast < most {
        let mut eligible: Vec<ObjectId> = Vec::new();
        for &card in cards {
            if !ways_of(&mut *g, card).is_empty() {
                eligible.push(card);
            }
        }
        let Some(&card) = cards_from(g, player, source, purpose, cards.to_vec(), eligible, 1, true)?.first() else { return Ok(()) };
        let ways = ways_of(&mut *g, card);
        let Some(way) = cast_way(g, player, card, ways)? else { return Ok(()) };
        g.cast_during_resolution_as(card, CastTerms { way: Some(way.way), caster: Some(player), ..terms })?;
        if g.obj(card).became.is_some() {
            cast += 1;
        }
    }
    Ok(())
}

/// "Exile the top `x` cards of `owner`'s library. You may cast any number of spells with mana value `x` or less from among them
/// without paying their mana costs" (CR 406, 608.2g, 118.9): the cards leave together, only those that reached exile are
/// offered (a replacement may send one elsewhere), and `player` casts them one at a time (`cast_up_to_among`). The mana value
/// is the spell's, judged by the way the card would be cast (CR 601.3e, 709.3a, 716.3a, 712.8c), so an Adventure, a split
/// card's half or a modal double-faced card's face is offered when it is `x` or less whatever the card's own mana value. A land
/// is not a spell, a spell with X in its cost is cast with X as zero (CR 107.3b), and a card not cast stays in exile. Kotis,
/// the Fangkeeper and Villainous Wealth print it.
pub fn exile_top_and_cast_free_within(g: &mut dyn Game, player: PlayerId, source: ObjectId, owner: PlayerId, x: u32) -> Result<(), Suspend> {
    let top = crate::top_of_library(g, owner, x as usize);
    let exiled: Vec<ObjectId> = g.exile_all(&top).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect();
    let terms = CastTerms { instead: Some(ManaCost::ZERO), ..CastTerms::default() };
    cast_up_to_among(g, player, source, Purpose::CastFree, &exiled, usize::MAX, terms, |_, _, w| w.mana_value <= x)
}

/// "Choose A or B": one of the words a card's text offers to choose between, words that otherwise have no rules meaning
/// (CR 607.2f), by index into its `labels`: `options` are the indices of the words offered, in the card's order. Asked even
/// when the choice is forced; the question is captioned with every word offered ("Frostcliff Siege: choose Jeskai or Temur").
/// Thanos, the Mad Titan's "choose odd or even" asks it as his power-up resolves.
pub fn option(g: &mut dyn Game, player: PlayerId, source: ObjectId, card: CardId, options: core::ops::Range<u8>) -> Result<u8, Suspend> {
    let start = options.start;
    Ok(start + one_of(g, player, source, options.map(|i| Label::Option(card, i)).collect())?)
}

/// "As [this] enters, choose A or B" (CR 614.12a, 607.2f): the controller chooses one of the words `def`'s text offers (the
/// `options` of its `labels`) before it enters, and the permanent keeps the choice while it is on the battlefield; it is
/// no copiable value (CR 707.2), so a copy entering makes its own choice (CR 707.5). `def` is the card whose text this is,
/// the caller's `&CARD`. The Khans of Tarkir Sieges ("Khans or Dragons": Monastery, Outpost, Palace, Citadel and Frontier
/// Siege), the Tarkir: Dragonstorm Sieges ("Jeskai or Temur": Frostcliff Siege; "Mardu or Jeskai": Windcrag Siege; the other
/// Tarkir: Dragonstorm Sieges name their own pair), Mirrodin Besieged ("Mirran or Phyrexian"), Gollum, Riddle Master and Lavabrink Venturer ("odd or even")
/// print it. The linked abilities read it with `chosen_option`.
///
/// "As [this] enters, choose a card type" (CR 607.2d) is this choice among the card types: the card's `labels` are
/// `CardType::WORDS` with all of them its `options` ("you may choose any card type", Serra's Emissary's ruling), and the
/// linked abilities read the type with `chosen_card_type`. Arachne, Psionic Weaver lists those that are not creature.
pub fn option_as_enters(g: &mut dyn Game, entering: &mut Entering, def: &'static CardDef, options: core::ops::Range<u8>) -> Result<(), Suspend> {
    let card = g.card_id(def);
    let start = options.start;
    let words = g.words_as_enters(entering);
    let modes = options.map(|i| Label::Option(card, i).with_words(words)).collect();
    let index = start + one_of_captured(g, entering.controller, entering.object, modes)?;
    entering.chosen_option = Some(ChosenOption { card, index });
    Ok(())
}

/// "Choose a number between `least` and `most`" (CR 107.1, 614.12a): endpoints are included, and the choice is asked even
/// when only one value is legal. `heading` is the card's named ability or instruction. Expel the Interlopers and Nyota
/// Uhura, Communications print this choice. A player who leaves the game as an "each player" step asks them chooses none, and
/// nobody does in their place (CR 800.4a): `least` is returned, which a card that compares the numbers leaves out with them
/// (Wheel of Misfortune).
pub fn number(g: &mut dyn Game, player: PlayerId, source: ObjectId, least: u32, most: u32, heading: &'static str) -> Result<u32, Suspend> {
    assert!(least <= most, "a number choice must have an inclusive nonempty range");
    match g.ask(player, RequestKind::ChooseNumber { source, least, most, heading })? {
        Answer::Announce(value) => Ok(value),
        Answer::Pass => Ok(least),
        _ => unreachable!("the core validates answers to ChooseNumber"),
    }
}

/// "As [this] enters, choose a number between `least` and `most" (CR 614.12a, 607.2d): the permanent keeps the chosen
/// value for its own linked abilities, including when the same card name is a different object after changing zones.
pub fn number_as_enters(g: &mut dyn Game, entering: &mut Entering, least: u32, most: u32, heading: &'static str) -> Result<(), Suspend> {
    entering.chosen_number = Some(number(g, entering.controller, entering.object, least, most, heading)?);
    Ok(())
}

/// The number chosen as this permanent entered, read by an ability of the text that chose it (CR 607.2d, 607.5).
pub fn chosen_number(q: &dyn Query, asker: &Asker) -> Option<u32> {
    q.state().chosen_number(q.linked_to(asker))
}

/// The word chosen as `asker`'s source entered (`option_as_enters`), by index into `def`'s `labels`, for "the chosen [word]" or
/// "• Jeskai — ..." of `def`'s text, read by the ability that asks (`Query::linked_to`): none if no choice was made, or if it
/// was made by an ability that one is not linked to (CR 607.2f, 607.5) - another card's, its own before a copy effect gave
/// it this text, or the permanent's own where an effect gave it the ability asking.
pub fn chosen_option(q: &dyn Query, asker: &Asker, def: &'static CardDef) -> Option<u8> {
    q.state().chosen_option(q.linked_to(asker)).filter(|c| std::ptr::eq(q.card(c.card), def)).map(|c| c.index)
}

/// "The chosen card type" (CR 607.2d): the card type chosen as `asker`'s source entered (`option_as_enters` among card
/// types), read by the ability that asks as `chosen_option` is. The word chosen says which, so a card's `labels` may list any
/// of the card types in any order. None if none was chosen, or if it is a type no object here has (`CardType::WORDS`: a
/// scheme, not a dungeon): nothing is of that type. Arachne, Psionic Weaver and Serra's Emissary print it.
pub fn chosen_card_type(q: &dyn Query, asker: &Asker) -> Option<CardType> {
    q.state().chosen_option(q.linked_to(asker)).and_then(|c| card_type_of(q.card(c.card), c))
}

/// `chosen_card_type` for a static ability, which reads through the layers (CR 613), of the source `id`.
pub fn chosen_card_type_in_layers(q: &dyn LayerQuery, id: ObjectId) -> Option<CardType> {
    q.state().chosen_option(q.linked_to(id)).and_then(|c| card_type_of(q.cards().get(c.card), c))
}

/// The card type the word `chosen`, one of `def`'s `labels`, names.
fn card_type_of(def: &CardDef, chosen: ChosenOption) -> Option<CardType> {
    CardType::named(def.labels.get(usize::from(chosen.index))?)
}

/// "As [this] enters, choose [a permanent]" (CR 614.12a, 607.2d): before it enters, its controller chooses one of the
/// permanents `rule` allows among `permanents` (the noun and count are the rule's: `select::up_to(1)` for "you may
/// choose"), and the permanent keeps the choice for as long as it is on the battlefield. Only what is on the battlefield as
/// the choice is made may be chosen: a permanent entering at the same time is not there yet (CR 614.12a; Dauntless
/// Bodyguard's and Metamorphic Alteration's rulings), nor is the one entering. Nobody is asked when `rule` allows none of
/// them, and nothing is chosen. It is not targeting (CR 115.10), so hexproof and shroud don't stop it. Only the abilities
/// of the text that asks refer to the choice (CR 607.2d, `chosen_object`): the engine keeps it with that text. The
/// choice is no copiable value (CR 707.2), so a copy entering makes its own (CR 707.5). Dauntless Bodyguard and Tyrannical
/// Pitlord ("another creature you control"), Scheming Fence ("you may choose a nonland permanent") and Metamorphic
/// Alteration ("a creature") print it.
pub fn object_as_enters(g: &mut dyn Game, entering: &mut Entering, permanents: Vec<ObjectId>, rule: Selection) -> Result<(), Suspend> {
    let (chooser, source) = (entering.controller, entering.object);
    let permanents: Vec<ObjectId> = permanents.into_iter().filter(|&id| id != source && g.obj(id).zone.is(ZoneKind::Battlefield)).collect();
    let none: &[ObjectId] = &[];
    if !cantrip_api::select::judge(&*g, &rule, &cantrip_api::select::Choice { chooser, source, candidates: &permanents, selected: none }).addable.any() {
        return Ok(());
    }
    let chosen = select(g, chooser, source, Purpose::ChooseAsEnters, permanents, rule)?;
    entering.chosen_object = chosen.first().copied();
    Ok(())
}

/// "The chosen [permanent]" of `by`'s text (CR 607.2d): the permanent chosen as `by`'s source entered (`object_as_enters`),
/// read by an ability linked to the one that chose it - `Query::linked` of a resolving ability, `Query::linked_to` of a
/// static one - from its source as it is or as it last existed, if it has left (CR 608.2h). None if nothing was chosen, if
/// `by` is not linked to that choice (CR 607.5: an ability of another text, or one a copy or grant effect gave it later), or
/// if the chosen permanent is no longer on the battlefield: one that left is gone, and if it has come back it is a new
/// object (CR 400.7) that was never chosen; one phased out is treated as though it doesn't exist until it phases in
/// (CR 702.26b).
pub fn chosen_object(q: &dyn Query, by: Linked) -> Option<ObjectId> {
    let chosen = q.state().chosen_object(by)?;
    let obj = q.obj(chosen);
    (obj.became.is_none() && obj.zone.is(ZoneKind::Battlefield)).then_some(chosen)
}

/// The labels "choose odd or even" offers, odd first: a card that asks it lists them as its `labels`.
pub const ODD_OR_EVEN: &[&str] = &["Odd", "Even"];

/// "Choose odd or even" (Thanos, the Mad Titan's power-up, as it resolves): true for odd. `card` is the card whose `labels`
/// are `ODD_OR_EVEN`. "As this enters, choose odd or even" is `option_as_enters`.
pub fn odd_or_even(g: &mut dyn Game, player: PlayerId, source: ObjectId, card: CardId) -> Result<bool, Suspend> {
    Ok(option(g, player, source, card, 0..2)? == 0)
}

/// "Choose odd or even. [Do something to] each creature with mana value of the chosen quality" (Extinction Event, Thanos, the
/// Mad Titan): the choice is made as the spell or ability resolves (CR 608.2d), and the creatures of that quality, any
/// player's and the source's own included, are returned for the caller to act on all at once. `card` is the card whose
/// `labels` are `ODD_OR_EVEN`.
pub fn creatures_of_chosen_quality(g: &mut dyn Game, item: &StackItem, card: CardId) -> Result<Vec<ObjectId>, Suspend> {
    let odd = odd_or_even(g, item.controller, item.object, card)?;
    Ok(g.state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && mana_value_of_quality(g, id, odd))
        .collect())
}

/// The labels "you may tap or untap [it]" offers: a card that asks it lists them as its `labels`.
pub const TAP_OR_UNTAP: &[&str] = &["Tap", "Untap", "Do nothing"];

/// "You may tap or untap target [permanent]" (CR 701.26): the target chosen as the ability went on the stack, and as it
/// resolves its controller chooses Tap, Untap or Do nothing (CR 608.2d); nothing if the target is no longer legal (CR
/// 608.2b). `card` is the card (the face) whose `labels` are `TAP_OR_UNTAP`. Sewer-veillance Cam and Iceberg Titan print it.
pub fn may_tap_or_untap_target(g: &mut dyn Game, item: &StackItem, card: CardId) -> Result<(), Suspend> {
    may_tap_or_untap_target_in_slot(g, item, card, 0)
}

/// `may_tap_or_untap_target` for the target in `slot`, for a spell with several ("you may tap or untap target permanent, then
/// you may tap or untap another target permanent"): each slot is judged and chosen on its own (CR 608.2b, 608.2d). Hidden
/// Strings prints it twice.
pub fn may_tap_or_untap_target_in_slot(g: &mut dyn Game, item: &StackItem, card: CardId, slot: usize) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, slot) else { return Ok(()) };
    match one_of(g, item.controller, item.object, vec![Label::Card(card, 0), Label::Card(card, 1), Label::Card(card, 2)])? {
        0 => g.tap(permanent),
        1 => g.untap(permanent),
        _ => {}
    }
    Ok(())
}

/// Whether an object's mana value is of the chosen quality, odd or even: zero is even (Gollum, Riddle Master; Thanos, the
/// Mad Titan).
pub fn mana_value_of_quality(q: &dyn Query, id: ObjectId, odd: bool) -> bool {
    (q.mana_value(id) % 2 == 1) == odd
}

/// `chosen_option` for a static ability's `affects`, which reads through the layers (CR 613): a Siege's "• Temur — Creatures
/// you control get +1/+0 ..." applies only while its source has the word chosen.
pub fn chosen_option_in_layers(q: &dyn LayerQuery, id: ObjectId, def: &'static CardDef) -> Option<u8> {
    q.state().chosen_option(q.linked_to(id)).filter(|c| std::ptr::eq(q.cards().get(c.card), def)).map(|c| c.index)
}
