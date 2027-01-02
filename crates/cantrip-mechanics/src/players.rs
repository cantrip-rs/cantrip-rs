//! "Each player" and "each opponent" steps (CR 101.4): the players are listed in turn order as the step begins, and each is
//! reached in turn. A player who has left the game by the time the step reaches them - a concession while an earlier player
//! was choosing, or as they were about to be asked - is no longer one of "each player" (CR 800.4a): they choose nothing and
//! no one chooses for them. (CR 800.4g, another player making the choice, is for a choice an object asks of a particular
//! player, such as "target opponent chooses".)

use cantrip_api::*;
use crate::targets::filters::nonland;

/// Whether an "each player" step that has come to `player` goes on with them: true while they are still in the game.
pub fn reached(g: &mut dyn Game, player: PlayerId) -> bool {
    g.still_in_game(player)
}

/// "Each [of `players`] chooses ..., then [what they chose is done together]" (CR 101.4): `step` for each player in the order
/// given (turn order from the active player, `apnap()`, or from the player the effect names) who is still in the game as it
/// reaches them (`reached`), each one's choices told to every player as they make them, so that each player after knows
/// them as they choose (CR 101.4b; a card in a hidden zone only as a card, CR 101.4a; `Game::choosing_in_turn`). The caller
/// does what was chosen once this returns. A question among the turns whose answer would say what a hidden card is goes
/// through `unannounced`; choices made in secret and then revealed are `each_in_secret`'s, never
/// this. Innocent Blood, Pox, Show and Tell and every "each player" mechanic print it.
pub fn each_in_turn(
    g: &mut dyn Game,
    players: &[PlayerId],
    mut step: impl FnMut(&mut dyn Game, PlayerId) -> Result<(), Suspend>,
) -> Result<(), Suspend> {
    g.choosing_in_turn(ChoicesTold::AsMade, &mut |g| {
        for &player in players {
            if reached(g, player) {
                step(g, player)?;
            }
        }
        Ok(())
    })
}

/// "Only your opponents may activate this ability" (CR 602.2, 102.3), for `activated_by`: the opponents of the controller of the
/// ability's source, whoever owns it, and never that controller. Clergy of the Holy Nimbus, Oft-Nabbed Goat and Soul Ransom print it.
pub fn only_your_opponents(q: &dyn Query, asker: &Asker, player: PlayerId) -> bool {
    q.state().opponents(asker.controller).any(|opponent| opponent == player)
}

/// The opponents of `player` with three or more poison counters (CR 122.1f, 102.3), in turn order: what a corrupted card asks of
/// ("corrupted" is an ability word, CR 207.2c). Viral Spawning and Wurmquake print it.
pub fn opponents_with_three_or_more_poison_counters(q: &dyn Query, player: PlayerId) -> Vec<PlayerId> {
    q.state().opponents(player).filter(|&p| q.state().player(p).poison() >= 3).collect()
}

/// "Each opponent who has three or more poison counters loses N life." (CR 119.3, 101.4) as an effect: those who have
/// three as this resolves (CR 608.2h), all at once. Phyrexian Atlas and Feed the Infection print it.
pub fn corrupted_opponents_lose_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> =
        opponents_with_three_or_more_poison_counters(g, item.controller).into_iter().map(|player| (player, N)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

const MAY_SCRY_ONE: Question = Question::new("Scry", "scry 1?", "", "Scry 1", "Don't scry");

/// "Each [of `players`] may scry 1" (`each_may_scry`). Eager Construct ("each player") and Myr Custodian ("each opponent") print it.
pub fn each_may_scry_one(g: &mut dyn Game, item: &StackItem, players: &[PlayerId]) -> Result<(), Suspend> {
    each_may_scry(g, item, players, 1, &MAY_SCRY_ONE)
}

/// "Each [of `players`] may scry `count`" (CR 101.4, 608.2d, 701.22c): each of them, in the order given (turn order from the active
/// player) and told what those before chose (CR 101.4b), answers `question`; then those who accepted scry their own libraries at
/// once (`scry_at_once`). `each_may_scry_one` is it for one card, and Model of Unity prints it for two.
pub fn each_may_scry(g: &mut dyn Game, item: &StackItem, players: &[PlayerId], count: usize, question: &'static Question) -> Result<(), Suspend> {
    let mut accepted: Vec<PlayerId> = Vec::new();
    each_in_turn(g, players, |g, player| {
        if crate::effects::ask_may(g, player, item.object, Purpose::Ask(question))? {
            accepted.push(player);
        }
        Ok(())
    })?;
    crate::scry_at_once(g, &accepted, item.object, count)
}

/// A question asked inside `each_in_turn` that is not told to the other players: one whose meaning rests on a hidden card
/// (`discard_two_unless_discarding`'s "discard one card of the quality", offered with none in hand too so that being asked
/// says nothing, CR 400.2): telling which was answered would say what the hand holds. What it leads to - the cards then
/// chosen, face down (CR 101.4a) - is told as usual.
pub fn unannounced<T>(g: &mut dyn Game, ask: impl FnOnce(&mut dyn Game) -> Result<T, Suspend>) -> Result<T, Suspend> {
    let (mut ask, mut answer) = (Some(ask), None);
    g.choosing_in_turn(ChoicesTold::Never, &mut |g| {
        if let Some(ask) = ask.take() {
            answer = Some(ask(g)?);
        }
        Ok(())
    })?;
    answer.ok_or(Suspend)
}

/// "Each [of `players`] secretly chooses ..., then those choices are revealed" (CR 101.4): as `each_in_turn`, but nobody is told a
/// choice while a player has yet to make theirs, and then every choice is told (`ChoicesTold::Together`). The secret votes
/// (`vote::secretly_for_options`) and Malik, Grim Manipulator's two choices are made this way.
pub fn each_in_secret(
    g: &mut dyn Game,
    players: &[PlayerId],
    mut step: impl FnMut(&mut dyn Game, PlayerId) -> Result<(), Suspend>,
) -> Result<(), Suspend> {
    g.choosing_in_turn(ChoicesTold::Together, &mut |g| {
        for &player in players {
            if reached(g, player) {
                step(g, player)?;
            }
        }
        Ok(())
    })
}

/// "Each opponent sacrifices a permanent of their choice unless they pay {N}" (CR 118.12a, 608.2d, 701.21a): each opponent in turn
/// order from the active player pays the generic cost `N`, making mana for it while asked (CR 605.3a), or chooses a permanent
/// they control. Each knows what those before them did (CR 101.4b), and the permanents chosen are sacrificed together once
/// every opponent has answered (CR 101.4). Rishadan Cutpurse ({1}), Rishadan Footpad ({2}) and Rishadan Brigand ({3}) print it.
pub fn each_opponent_sacrifices_a_permanent_unless_pays<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static PAY_OR_SACRIFICE: Question = Question::new("Pay", "pay {cost}, or sacrifice a permanent?", "", "Pay {cost}", "Sacrifice a permanent").no_default();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut chosen = Vec::new();
    each_in_turn(g, &opponents, |g, opponent| {
        let cost = Cost { mana: generic(N), ..Cost::NONE };
        if !g.may_pay(g.item_asker(item, opponent), item.object, cost, &PAY_OR_SACRIFICE)? {
            let permanents = g.permanents_of(opponent);
            chosen.extend(crate::chosen_to_sacrifice(g, opponent, item.object, 1, permanents)?.into_iter().map(|id| (opponent, id)));
        }
        Ok(())
    })?;
    g.sacrifice_each(&chosen);
    Ok(())
}

/// The choices "[a player] loses N life unless they sacrifice a nonland permanent of their choice or discard a card" asks, in the
/// order of the card's `labels`: "Sacrifice a nonland permanent", "Discard a card", and giving neither ("Lose N life").
const SACRIFICE: u8 = 0;
const DISCARD: u8 = 1;
const NEITHER: u8 = 2;

/// "Each opponent loses `life` life unless that player sacrifices a nonland permanent of their choice or discards a card" (or
/// "unless they discard a card or sacrifice a creature"), done `times` over (Rottenmouth Viper's "for each blight counter on
/// it"; Perforating Artist's and Polygraph Orb's once). `sacrifice` is the permanents the sacrifice may be of
/// (`targets::filters::nonland`, `targets::filters::creature`). `card` is the card whose `labels` are the sacrifice, "Discard a
/// card" and "Lose N life", in that order.
///
/// Each opponent in turn order (CR 101.4) makes all of their choices - one for each time: to sacrifice a permanent,
/// to discard a card, or to lose the life, a permanent or card already chosen not chosen again, and losing the life the one
/// choice left to a player with neither - and then all the actions happen together (the Viper's rulings, CR 101.4): every
/// sacrifice, every discard and every loss of life at once, a player losing life "the appropriate number of times" - one
/// loss for each time it was chosen, each its own occurrence (`Game::together`).
pub fn each_opponent_loses_life_unless_sacrifices_or_discards(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, sacrifice: ObjectFilter, times: u32, life: i32) -> Result<(), Suspend> {
    let card = g.card_id(card);
    let mut chosen = Vec::new();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    each_in_turn(g, &opponents, |g, opponent| {
        for i in 0..times {
            // A concession as one of their choices was asked leaves the rest unasked (CR 800.4a).
            if i > 0 && !reached(g, opponent) {
                break;
            }
            if !sacrifices_or_discards(g, item, card, opponent, sacrifice, &mut chosen)? {
                chosen.push(Together::Life { player: opponent, amount: -life });
            }
        }
        Ok(())
    })?;
    g.together(&chosen);
    Ok(())
}

/// "Each opponent may sacrifice a permanent (`sacrifice`) of their choice or discard a card" as a sentence of its own, the next one
/// doing something to "each opponent who didn't" (Osseous Sticktwister's "Then this creature deals damage equal to its power to each
/// opponent who didn't sacrifice a permanent or discard a card this way"; Zoyowa Lava-Tongue's "Zoyowa deals 3 damage to each opponent
/// who didn't"). Each opponent in turn order (CR 101.4) chooses to sacrifice a permanent `sacrifice` allows, to discard a card, or
/// neither, asked only when they have one to give, and then every sacrifice and every discard happens together (the rulings,
/// `Game::together`). Returns the opponents who gave neither, in turn order, for the caller's next sentence, which follows this one
/// (CR 608.2c). `card` is the card whose `labels` are the sacrifice, "Discard a card" and giving neither, in that order.
pub fn each_opponent_may_sacrifice_or_discard(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, sacrifice: ObjectFilter) -> Result<Vec<PlayerId>, Suspend> {
    let card = g.card_id(card);
    let mut chosen = Vec::new();
    let mut neither = Vec::new();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    each_in_turn(g, &opponents, |g, opponent| {
        if !sacrifices_or_discards(g, item, card, opponent, sacrifice, &mut chosen)? {
            neither.push(opponent);
        }
        Ok(())
    })?;
    g.together(&chosen);
    Ok(neither)
}

/// "Target opponent [or player] loses `LIFE` life unless they sacrifice a nonland permanent of their choice or discard a card" as an
/// ability's whole effect (CR 608.2d, 119.3, 701.9, 701.21a), its target slot saying which players it may name: the target player
/// chooses once as it resolves to sacrifice a nonland permanent, to discard a card, or to lose the life, and always may lose the
/// life, even holding cards and permanents (the rulings); with neither to give they lose it. The choice is done as one action
/// (`Game::together`). With the target gone the ability does nothing (CR 608.2b). The ability's card's `labels` are "Sacrifice a
/// nonland permanent", "Discard a card" and "Lose N life", in that order. Thornplate Intimidator and Starseer Mentor print it.
pub fn target_player_loses_life_unless_sacrifices_or_discards<const LIFE: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    player_loses_life_unless_sacrifices_or_discards::<LIFE>(g, item, player)
}

/// `target_player_loses_life_unless_sacrifices_or_discards` for a `player` the ability knows some other way, with the same labels.
/// Torment of Scarabs prints it of the player whose upkeep it is.
pub fn player_loses_life_unless_sacrifices_or_discards<const LIFE: i32>(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<(), Suspend> {
    let mut chosen = Vec::new();
    if !sacrifices_or_discards(g, item, item.ability.card, player, nonland, &mut chosen)? {
        chosen.push(Together::Life { player, amount: -LIFE });
    }
    g.together(&chosen);
    Ok(())
}

/// "Spells and abilities your opponents control can't cause you to sacrifice permanents." (CR 101.2, 701.21), a `cause_rules`
/// entry: refused only where an opponent's spell or ability would make this permanent's controller sacrifice. Costs that player
/// pays, and what their own spells and abilities instruct, are untouched (the rulings of Sigarda, Host of Herons), and
/// discarding and searching are not named. Tajuru Preserver and Sigarda print it.
pub fn opponents_cant_make_you_sacrifice(_: &dyn Query, asker: &Asker, causer: PlayerId, player: PlayerId, kind: CauseKind) -> bool {
    !(kind == CauseKind::Sacrifice && player == asker.controller && causer != asker.controller)
}

/// "Any opponent may have it deal N damage to them. If a player does, sacrifice this creature" (CR 101.4, 608.2d, 120.3): each opponent
/// in turn order chooses, knowing what those before them chose; the damage is then dealt to everyone who chose it at once, and
/// the ability's controller sacrifices its source if anyone chose it, even if the damage was prevented (CR 118.12). A source that has already
/// left the battlefield still deals the damage, as it last existed (CR 113.7a). Vexing Devil (4) and Longhorn Firebeast (5) print it.
pub fn any_opponent_may_take_damage_to_sacrifice_this<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static ASK: Question =
        Question::new("TakeDamage", "have {source} deal its damage to you?", "If you do, it is sacrificed", "Take the damage", "Don't").no_default();
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| g.state().opponents(item.controller).any(|o| o == p)).collect();
    let mut takers = Vec::new();
    each_in_turn(g, &opponents, |g, opponent| {
        if crate::effects::ask_may(g, opponent, item.object, Purpose::Ask(&ASK))? {
            takers.push(opponent);
        }
        Ok(())
    })?;
    if takers.is_empty() {
        return Ok(());
    }
    let damage: Vec<(ObjectId, Target, u32)> = takers.iter().map(|&p| (item.object, Target::Player(p), N)).collect();
    g.damage_together(&damage);
    g.end_sentence();
    g.sacrifice(item.controller, &[item.object]);
    Ok(())
}

/// One choice of `player` to sacrifice a permanent (`sacrifice`) of their choice, to discard a card, or neither, asked with `card`'s
/// labels, a permanent or card already in `chosen` not offered again, and neither the one choice left (asked nothing) to a player with
/// nothing to give. The permanent or card chosen goes into `chosen`; false when they gave neither.
fn sacrifices_or_discards(g: &mut dyn Game, item: &StackItem, card: CardId, player: PlayerId, sacrifice: ObjectFilter, chosen: &mut Vec<Together>) -> Result<bool, Suspend> {
    sacrifices_or_discards_if(g, item, card, player, sacrifice, true, chosen)
}

/// "[A player] discards a card or sacrifices a permanent" (CR 608.2d, 701.9a, 701.21a), an instruction with no third choice: `player`
/// chooses which, asked with the first two labels of the resolving ability's card ("Sacrifice a permanent", "Discard a card"), and then the
/// card or the permanent, which go into `chosen` for the caller to do with every other player's (`Game::together`). One who has
/// only the one to give is not asked which, and one with neither gives nothing. Eumidian Wastewaker prints it.
pub fn must_sacrifice_or_discard(g: &mut dyn Game, item: &StackItem, player: PlayerId, sacrifice: ObjectFilter, chosen: &mut Vec<Together>) -> Result<(), Suspend> {
    sacrifices_or_discards_if(g, item, item.ability.card, player, sacrifice, false, chosen).map(|_| ())
}

/// The question of both: `may_refuse` offers `NEITHER` too.
fn sacrifices_or_discards_if(g: &mut dyn Game, item: &StackItem, card: CardId, player: PlayerId, sacrifice: ObjectFilter, may_refuse: bool, chosen: &mut Vec<Together>) -> Result<bool, Suspend> {
    let asker = g.item_asker(item, player);
    let permanents: Vec<ObjectId> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| sacrifice(g, &asker, id) && !chosen.iter().any(|part| matches!(*part, Together::Sacrifice { permanent, .. } if permanent == id)) && g.can_sacrifice(player, id))
        .collect();
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let cards: Vec<ObjectId> = hand.iter().copied().filter(|&c| !chosen.iter().any(|part| matches!(*part, Together::Discard { card } if card == c))).collect();
    let mut options = Vec::new();
    if !permanents.is_empty() {
        options.push(SACRIFICE);
    }
    if !cards.is_empty() {
        options.push(DISCARD);
    }
    if may_refuse {
        options.push(NEITHER);
    }
    let choice = match options[..] {
        [] => NEITHER,
        [only] => only,
        _ => {
            let labels = options.iter().map(|&i| Label::Card(card, i)).collect();
            options[crate::choose::one_of(g, player, item.object, labels)? as usize]
        }
    };
    match choice {
        SACRIFICE => chosen.extend(crate::choose::cards(g, player, item.object, Purpose::Sacrifice, permanents, 1, false)?.into_iter().map(|permanent| Together::Sacrifice { player, permanent })),
        DISCARD => chosen.extend(crate::choose::cards_from(g, player, item.object, Purpose::Discard, hand, cards, 1, false)?.into_iter().map(|card| Together::Discard { card })),
        _ => return Ok(false),
    }
    Ok(true)
}

/// "Each other player may draw up to `N` cards" (CR 101.4, 121.2c): each player but the ability's controller, in turn order, chooses
/// how many, knowing what those before them chose, and then they draw in that order. Shah of Naar Isle says "each opponent" of the
/// same players. Indentured Djinn and Shah of Naar Isle print it, with three.
pub fn each_other_player_may_draw_up_to<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let mut draws = Vec::new();
    each_in_turn(g, &others, |g, player| {
        draws.push((player, crate::effects::how_many_to_draw_up_to(g, player, item.object, N)?));
        Ok(())
    })?;
    for (player, n) in draws {
        g.draw(player, n);
    }
    Ok(())
}

/// "A player has more [of something] than each other player" (CR 102.1, 800.4a): the one player still in the game with the
/// highest `count`, or `None` when two or more are tied for it. Ghazbán Ogre (life) and Sokenzan Renegade (cards in hand) ask
/// it as their intervening "if" and again for who gains control (CR 603.4).
pub fn with_more_than_each_other(q: &dyn Query, count: impl Fn(PlayerId) -> i64) -> Option<PlayerId> {
    let leader = q.state().apnap().max_by_key(|&p| count(p))?;
    q.state().apnap().all(|p| p == leader || count(p) < count(leader)).then_some(leader)
}

/// The one player with more life than each other player.
fn life_leader(q: &dyn Query) -> Option<PlayerId> {
    with_more_than_each_other(q, |p| i64::from(q.state().player(p).life))
}

/// "If a player has more life than each other player", an intervening "if" (CR 603.4). Ghazbán Ogre and Wild Dogs print it.
pub fn has_life_leader(q: &dyn Query, _: &Asker) -> bool {
    life_leader(q).is_some()
}

/// "The player with the most life gains control of this creature" with no duration (CR 611.2a), after `has_life_leader`: whoever has
/// the most as the ability resolves. Ghazbán Ogre and Wild Dogs print it.
pub fn life_leader_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(leader) = life_leader(g) {
        g.gain_control(item.object, item.object, leader, Duration::Indefinite);
    }
    Ok(())
}

/// "Any opponent may sacrifice a creature of their choice" (CR 101.4, 608.2c, 701.21a): each opponent of `item`'s controller in turn
/// order chooses one of the creatures they can sacrifice, or none, knowing the choices made before theirs and whether or not an
/// earlier opponent chose one, and then all the chosen creatures are sacrificed at once. Whether any was, for the "if a
/// player does" or "if no one does" that follows. Innocent Traveler, Desecration Demon and Clackbridge Troll print it.
pub fn any_opponent_may_sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&player| player != item.controller).collect();
    let mut sacrifices: Vec<(PlayerId, ObjectId)> = Vec::new();
    each_in_turn(g, &opponents, |g, opponent| {
        let creatures = crate::choose::creatures_of(g, opponent).into_iter().filter(|&id| g.can_sacrifice(opponent, id)).collect();
        let rule = crate::select::creature_permanents(crate::select::up_to(1));
        let chosen = crate::choose::select(g, opponent, item.object, Purpose::Sacrifice, creatures, rule)?;
        sacrifices.extend(chosen.into_iter().map(|creature| (opponent, creature)));
        Ok(())
    })?;
    Ok(!g.sacrifice_each(&sacrifices).is_empty())
}
