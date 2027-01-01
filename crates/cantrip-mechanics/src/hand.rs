//! Looking into a player's hand and taking a card from it (CR 701.9, 701.17).

use crate::choose;
use crate::select::Selection;
use cantrip_api::*;

/// "Target player reveals their hand. You choose a card from it [that passes `eligible`]": the hand is revealed, and the
/// ability's controller chooses one eligible card. The revealing is the looking; when nothing in the hand is eligible
/// there is no choice to make, so none is asked (CR 608.2d), and nothing at all for an empty hand. The cards chosen are left for the
/// caller to discard or exile. Duress, Thoughtseize and Inquisition of Kozilek print it (`purpose` is the question's: a
/// discard (`Purpose::TakeFromHand`) or an exile (`Purpose::Exile`): the question says which, to whoever is choosing).
pub fn choose_from_revealed_hand(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
    purpose: Purpose,
    eligible: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    choose_from_revealed_hand_of_kind(g, item, player, purpose, "", eligible)
}

/// `choose_from_revealed_hand` for a card that says what it may take ("nonland", "artifact or creature"): `kind` is its own
/// words, which the question says to the chooser. Intimidation Tactics, Thoughtseize and Grief print one.
pub fn choose_from_revealed_hand_of_kind(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
    purpose: Purpose,
    kind: &'static str,
    eligible: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    if hand.is_empty() {
        return Ok(Vec::new());
    }
    g.reveal(player, &hand);
    let eligible: Vec<ObjectId> = hand.iter().copied().filter(|&c| eligible(&*g, c)).collect();
    Ok(choose::cards_from_kind(g, item.controller, item.object, purpose, kind, hand, eligible, 1, false)?.into_iter().take(1).collect())
}

/// "Target opponent reveals their hand. You draw a card for each [land type] and [color] card in it" (CR 701.20a, 121.1): a card that
/// is both is one card in the hand, so it is counted once (CR 105.2, 205.3i), and both words are read through the spell's own text
/// (CR 612.2). Nothing if the player is no longer a legal target (CR 608.2b). `SUBTYPE` is `lands::sub(Subtype::Forest)` and `COLOR`
/// `cost_reduction::color(Color::Green)`. Baleful Stare (Mountain and red) and Withering Gaze (Forest and green) print it.
pub fn target_reveals_hand_and_you_draw_for_each<const SUBTYPE: u16, const COLOR: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let hand = g.hand_of(player).to_vec();
    g.reveal(player, &hand);
    g.end_sentence();
    let subtype = crate::lands::word(g, item.object, SUBTYPE);
    let color = g.words(item.object).color(Color::ALL[COLOR as usize]);
    let count = hand.iter().filter(|&&card| g.chars(card).has_subtype(subtype) || g.chars(card).colors.has(color)).count();
    g.draw(item.controller, count as u32);
    Ok(())
}

/// `choose_from_revealed_hand`, then the player discards what was chosen, together (CR 701.9a), still revealed (CR
/// 701.20a, `Game::discard_revealed`). The cards discarded.
pub fn discard_chosen_from_revealed_hand(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
    purpose: Purpose,
    eligible: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    discard_chosen_from_revealed_hand_of_kind(g, item, player, purpose, "", eligible)
}

/// "Draw a card, then exile a card from your hand face down" (CR 406.3, 607.2a): the card, which the ability's controller
/// chooses, is exiled with this permanent, whose controller may look at it. An empty hand exiles nothing. Bane Alley Broker
/// and Jacob Hauken, Inspector print it.
pub fn draw_then_exile_a_card_face_down_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    crate::effects::draw(g, item, 1)?;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, hand, crate::select::cards(crate::select::as_many_as_can(1)))?;
    let exiled = g.exile_face_down(&chosen, Some(g.linked(item)));
    g.controller_may_look(&exiled);
    Ok(())
}

/// `discard_chosen_from_revealed_hand` for a card that says what may be taken ("nonland"): Thoughtseize, Grief and Humiliate.
pub fn discard_chosen_from_revealed_hand_of_kind(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
    purpose: Purpose,
    kind: &'static str,
    eligible: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let chosen = choose_from_revealed_hand_of_kind(g, item, player, purpose, kind, eligible)?;
    g.discard_revealed(&chosen);
    Ok(chosen)
}

/// "Target [player or opponent] reveals their hand. You choose a card from it. That player discards that card." (CR 701.20a, 701.9a):
/// any card, a land too, of the first target's hand; nothing if that player is no longer a legal target (CR 608.2b). Nightmare Void
/// (target player) and He Who Hungers (target opponent) print it.
pub fn first_target_discards_a_card_you_choose(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        discard_chosen_from_revealed_hand(g, item, player, Purpose::TakeFromHand, |_, _| true)?;
    }
    Ok(())
}

/// "Has one or fewer cards in hand" (CR 402.1). Bandit's Talent, Shrieking Affliction and Davriel, Rogue Shadowmage print it.
pub fn has_one_or_fewer_cards(q: &dyn Query, player: PlayerId) -> bool {
    q.state().zone(Zone::hand(player)).len() <= 1
}

/// "At the beginning of each opponent's upkeep, if that player has one or fewer cards in hand" (CR 603.4): the player whose upkeep it
/// is, checked as the step begins and again as the ability resolves. Bandit's Talent, Shrieking Affliction and Davriel, Rogue
/// Shadowmage print it.
pub fn active_player_has_one_or_fewer_cards(q: &dyn Query, _: &Asker) -> bool {
    has_one_or_fewer_cards(q, q.state().turn.active)
}

/// `choose_from_revealed_hand_of_kind`, then the cards chosen are exiled (CR 701.13), together: "Target opponent reveals their hand.
/// You choose [a card of `kind`] from it. Exile that card." Nothing is exiled when nothing was chosen. Cruelclaw's Heist,
/// Intimidation Tactics and Biting-Palm Ninja print it. The cards exiled.
pub fn exile_chosen_from_revealed_hand_of_kind(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
    kind: &'static str,
    eligible: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let chosen = choose_from_revealed_hand_of_kind(g, item, player, Purpose::Exile, kind, eligible)?;
    Ok(g.exile_all(&chosen))
}

/// `exile_chosen_from_revealed_hand_of_kind` for "a nonland card": Cruelclaw's Heist and Biting-Palm Ninja print it.
pub fn exile_chosen_nonland_from_revealed_hand(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<Vec<ObjectId>, Suspend> {
    exile_chosen_from_revealed_hand_of_kind(g, item, player, "nonland", |q, c| !q.chars(c).is(CardType::Land))
}

/// "Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it. You may cast
/// that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell" (CR
/// 701.20a, 701.13a, 609.4b): the item's controller chooses one nonland card among the revealed hand and the graveyard, if there is
/// one, and may cast the card it becomes in exile (CR 400.7) for its own costs and timing. Mana of any color pays colored costs only,
/// so {C} still needs colorless mana (CR 107.4c). An exile replaced to another zone gives no permission. Covetous Urge and Psychic
/// Intrusion print it.
pub fn exile_nonland_from_revealed_hand_or_graveyard_may_cast(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in exile_a_nonland_card_from_revealed_hand_or_graveyard(g, item)? {
        g.allow_play(card, item.controller, PlayGrant { any_color: true, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it." (CR 701.20a,
/// 701.13a, 608.2b, 608.2d): one choice over both zones, made if there is any nonland card in either, so an empty hand still
/// leaves the graveyard. Nothing if the first target is no longer legal. The cards exiled, as the new objects. Memory Leak prints
/// it, and Covetous Urge and Psychic Intrusion add a permission to cast the card.
pub fn exile_a_nonland_card_from_revealed_hand_or_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<Vec<ObjectId>, Suspend> {
    let Some(opponent) = crate::targets::player(g, item, 0) else { return Ok(Vec::new()) };
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    if !hand.is_empty() {
        g.reveal(opponent, &hand);
    }
    g.end_sentence();
    let shown: Vec<ObjectId> = hand.into_iter().chain(g.state().graveyard_cards(opponent)).collect();
    let rule = Selection::of(crate::select::as_many_as_can(1), &[crate::select::NONLAND]).called("nonland");
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::Exile, shown, rule)?;
    Ok(g.exile_all(&chosen))
}

/// "[Target opponent] reveals their hand. You choose [a card of `kind`] from it. Exile that card until [this creature] leaves the
/// battlefield." (CR 701.20a, 701.13a, 610.3): as `exile_chosen_from_revealed_hand_of_kind`, but the chosen card is exiled with a second
/// one-shot effect that returns it to its previous zone once the ability's source leaves the battlefield (CR 610.3). Nothing is
/// exiled when nothing was chosen, or when the source has already left before the exile happens (CR 610.3b). Returns the cards
/// exiled. Kitesail Freebooter and Brain Maggot print it.
pub fn exile_chosen_from_revealed_hand_until_source_leaves(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
    kind: &'static str,
    eligible: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let chosen = choose_from_revealed_hand_of_kind(g, item, player, Purpose::Exile, kind, eligible)?;
    if chosen.is_empty() {
        return Ok(Vec::new());
    }
    Ok(g.exile_with(&chosen, g.linked(item), true))
}

/// "[Target opponent] reveals their hand. You choose a nonland card from it. That player discards that card." (CR 701.9a): the
/// hand is revealed, and when no nonland card is there to take there is no choice to make, so none is asked (CR 608.2d), as for any
/// `choose_from_revealed_hand`. Grief, Humiliate and
/// Down, Down to Goblin-town print it.
pub fn discard_chosen_nonland_from_revealed_hand(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<Vec<ObjectId>, Suspend> {
    discard_chosen_from_revealed_hand_of_kind(g, item, player, Purpose::TakeFromHand, "nonland", |q, c| !q.chars(c).is(CardType::Land))
}

/// "Target opponent reveals their hand. You choose a nonland card from it. That player discards that card." (CR 701.9a, 608.2b):
/// nothing if the opponent is no longer a legal target as the spell resolves. Cerebral Confiscation's second mode, Down,
/// Down to Goblin-town, Pilfer, The Torment of Gollum and Toll of the Invasion print it.
pub fn target_opponent_discards_chosen_nonland(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = crate::targets::player(g, item, 0) else { return Ok(()) };
    discard_chosen_nonland_from_revealed_hand(g, item, opponent)?;
    Ok(())
}

/// "[Target player] reveals their hand. You choose an artifact or creature card from it. That player discards that card." (CR 701.9a,
/// 205.2a): a card that is an artifact, a creature or both (an artifact creature is one card), and none being there, no choice is
/// asked (CR 608.2d). Visage of Dread and Poison the Waters print it.
pub fn discard_chosen_artifact_or_creature_from_revealed_hand(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Result<Vec<ObjectId>, Suspend> {
    discard_chosen_from_revealed_hand_of_kind(g, item, player, Purpose::TakeFromHand, "artifact or creature", |q, c| {
        let chars = q.chars(c);
        chars.is(CardType::Artifact) || chars.is(CardType::Creature)
    })
}

/// "[Target opponent] reveals their hand. You choose a nonland permanent card from it. That player discards that card." (CR 701.9a,
/// 110.4a): only an artifact, battle, creature, enchantment or planeswalker card may be taken, and none being there, no choice is
/// asked (CR 608.2d). Solve for Disappointment and Auntie's Sentence print it.
pub fn discard_chosen_nonland_permanent_from_revealed_hand(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
) -> Result<Vec<ObjectId>, Suspend> {
    discard_chosen_from_revealed_hand_of_kind(g, item, player, Purpose::TakeFromHand, "nonland permanent", |q, card| {
        crate::targets::is_nonland_permanent_card(&q.chars(card))
    })
}

/// The whole effect "Target opponent reveals their hand. You choose a nonland permanent card from it. That player discards that card."
/// (CR 701.9a, 110.4a) for a spell or mode whose target 0 is the opponent: nothing happens when that target is no longer legal
/// (CR 608.2b). Auntie's Sentence, Dai Li Indoctrination and Solve for Disappointment print it.
pub fn target_opponent_discards_chosen_nonland_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = crate::targets::player(g, item, 0) else { return Ok(()) };
    discard_chosen_nonland_permanent_from_revealed_hand(g, item, opponent)?;
    Ok(())
}

/// "[Player] reveals `count` cards from their hand and you choose one of them. That player discards that card." (CR 608.2d, 701.9a,
/// 701.20a): the player whose hand it is chooses which cards to reveal, the whole hand when it holds no more than `count`; then the
/// ability's controller chooses one of the cards revealed, and it is discarded, still revealed. A `count` of zero or an empty hand
/// reveals nothing, and nothing is asked. Cabal Interrogator (X cards), Klaw, Sonic Subjugator and Acquisitions Expert print it.
pub fn reveals_some_you_choose_one_to_discard(g: &mut dyn Game, item: &StackItem, player: PlayerId, count: u32) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    if hand.is_empty() || count == 0 {
        return Ok(());
    }
    let rule = crate::select::cards(crate::select::as_many_as_can(count));
    let revealed = choose::select(g, player, item.object, Purpose::Reveal, hand, rule)?;
    g.reveal(player, &revealed);
    let chosen = choose::select(g, item.controller, item.object, Purpose::TakeFromHand, revealed, crate::select::CARD)?;
    g.discard_revealed(&chosen);
    Ok(())
}

/// "Look at [player]'s hand and choose [cards] from it. That player discards [those cards]." (CR 608.2d, 701.9a, 701.20e): only the
/// ability's controller sees the hand, `rule` says how many cards they choose, and those are discarded together. Thrull Surgeon (a
/// card), Mind Warp (X cards) and Discordant Dirge (up to X cards) print it.
pub fn look_at_hand_and_discard_chosen(g: &mut dyn Game, item: &StackItem, player: PlayerId, rule: Selection) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.look_at(item.controller, &hand);
    let chosen = choose::select(g, item.controller, item.object, Purpose::TakeFromHand, hand, rule)?;
    g.discard_together(&chosen);
    Ok(())
}

/// "Exile all cards from [`player`'s] hand face down" (CR 406.3), exiled with the ability's source (CR 607.2a): all of them together. The
/// new objects, none for an empty hand. Suppress, Ignorant Bliss, Bottled Cloister and Moonring Mirror print it.
pub fn exile_hand_face_down(g: &mut dyn Game, item: &StackItem, player: PlayerId) -> Vec<ObjectId> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.exile_face_down(&hand, Some(g.linked(item)))
}

/// "Look at target player's hand": Glasses of Urza and Gitaxian Probe.
/// The ability's controller alone sees the target's current hand.
pub fn look_at_target_players_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        g.look_at(item.controller, &hand);
    }
    Ok(())
}

/// "Look at target player's hand. You may choose a card from it": Deep-Cavern Bat and Oildeep Gearhulk (CR 701.20e, 608.2d).
pub fn look_and_may_choose(
    g: &mut dyn Game,
    item: &StackItem,
    player: PlayerId,
    purpose: Purpose,
    rule: Selection,
) -> Result<Option<ObjectId>, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    Ok(choose::select(g, item.controller, item.object, purpose, hand, rule)?.first().copied())
}

/// "[Player] reveals their hand. You may choose a [kind of] card from it. If you do, that player discards that card." (CR 701.20a,
/// 608.2d, 701.9a), and whether a card was chosen, for the "if you don't" that follows. The choice is made in view of the whole
/// hand, so it is asked even when `rule` allows none of its cards; an empty hand asks nothing. Binding Negotiation, Reckoner
/// Shakedown and Traumatic Revelation print it.
pub fn reveal_and_may_choose_discard(g: &mut dyn Game, item: &StackItem, player: PlayerId, rule: Selection) -> Result<bool, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    if !hand.is_empty() {
        g.reveal(player, &hand);
    }
    let Some(card) = look_and_may_choose(g, item, player, Purpose::TakeFromHand, rule)? else { return Ok(false) };
    g.discard_revealed(&[card]);
    Ok(true)
}

/// "Exile [that card]. For as long as that card remains exiled, its owner may play it. A spell cast this way costs {2} more to
/// cast." (CR 400.7, 601.2f): the permission is for the card's owner and lasts while it stays in exile; nothing if it did not reach
/// exile (a replacement sent it elsewhere) or is a token. Elite Spellbinder and Invasion of Gobakhan print it.
pub fn exile_owner_may_play_for_two_more(g: &mut dyn Game, card: ObjectId) {
    crate::effects::exile_and_owners_may_play(g, &[card], PlayGrant { lands: true, more: 2, ..PlayGrant::CAST });
}

/// "You may put a creature card from your hand onto the battlefield" as an ability's whole effect (CR 608.2d):
/// `may_put_onto_battlefield` for its controller. Akul the Unrepentant, Champion of Rhonas, Elvish Piper and Monster Manual print it.
pub fn may_put_a_creature_card_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Creature))?;
    Ok(())
}

/// "Put any number of creature cards from your hand onto the battlefield" as an ability's whole effect (CR 608.2d): the creature
/// cards chosen from the whole hand, none, some or all, entering untapped all at once, so each sees the others enter. Ghalta,
/// Stampede Tyrant and Myojin of Life's Web print it.
pub fn put_any_number_of_creature_cards_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_put_up_to_onto_battlefield(g, item.controller, item.object, crate::select::creature_cards(crate::select::ANY_NUMBER))?;
    Ok(())
}

/// "You may put an artifact card from your hand onto the battlefield" as an ability's whole effect (CR 608.2d):
/// `may_put_onto_battlefield` for its controller. Copper Gnomes and Master Transmuter print it.
pub fn may_put_an_artifact_card_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_put_onto_battlefield(g, item.controller, item.object, |c| c.is(CardType::Artifact))?;
    Ok(())
}

/// "Each [of `players`] may put [cards] from their hand onto the battlefield" (CR 101.4, 608.2d): each of them, in the order given
/// (turn order from the active player), chooses the cards `rule` selects from their own hand, asked whenever it holds a card
/// (CR 400.2), and those after know how many cards were chosen but not which (CR 101.4a); then all the chosen cards enter at once,
/// each under the control of the player who chose it (CR 110.2a). Charmed Griffin and Hunted Wumpus (each other player, one card),
/// Tempting Wurm (each opponent, any number) and Show and Tell (each player, one card) print it.
pub fn each_may_put_onto_battlefield(g: &mut dyn Game, players: &[PlayerId], source: ObjectId, rule: Selection) -> Result<(), Suspend> {
    let mut entering: Vec<(ObjectId, PlayerId, bool, PlayerId)> = Vec::new();
    crate::players::each_in_turn(g, players, |g, player| {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        let chosen = choose::select(g, player, source, Purpose::PutOntoBattlefield, hand, rule.clone())?;
        entering.extend(chosen.into_iter().map(|card| (card, player, false, player)));
        Ok(())
    })?;
    g.put_all_onto_battlefield_by(&entering, &[])?;
    Ok(())
}

/// "You may put a [kind of] card from your hand onto the battlefield" (CR 608.2d, 101.4): one card of the hand that passes
/// `eligible`, chosen as an "up to one" with the whole hand shown, then put onto the battlefield under the player's control
/// (an Aura chooses what it enchants as it enters, CR 303.4f). Asked whenever the hand has a card, even with none eligible:
/// asking only then would tell the other seats the hand holds one (CR 400.2, `choose::cards_from`). The new object, or
/// none if nothing was put; it may have left the battlefield again by the time the caller looks. Kona, Rescue Beastie, Uro,
/// Sneak Attack, Flash and Through the Breach print it.
pub fn may_put_onto_battlefield(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    eligible: impl Fn(&Chars) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    put_from_hand(g, player, source, false, |g, c| eligible(&g.chars(c)))
}

/// "Choose a card name. Target opponent reveals `count` cards at random from their hand. Then that player discards all cards with
/// that name revealed this way" (CR 201.4, 701.9b, 701.20a): the ability's controller names any card, `count` random cards of `opponent`'s
/// hand are revealed, and those with the name are discarded, still revealed. The name comes first, so it is still asked when the hand
/// is empty. Nebuchadnezzar (X cards) and Dementia Sliver (one) print it.
pub fn name_and_discard_random_matches(g: &mut dyn Game, item: &StackItem, opponent: PlayerId, count: usize) -> Result<(), Suspend> {
    let Some(name) = crate::effects::name_a_card(g, item, NameKind::ANY, None)? else { return Ok(()) };
    g.end_sentence();
    let shown = crate::cards_at_random_from_hand(g, opponent, count);
    g.reveal(opponent, &shown);
    g.end_sentence();
    let matching: Vec<_> = shown.into_iter().filter(|&id| crate::library::object_has_name(g, id, name)).collect();
    g.discard_revealed(&matching);
    Ok(())
}

/// "You may put a [kind of] card from your hand or graveyard onto the battlefield" (CR 608.2d): the player's hand and graveyard
/// shown together, up to one card `selection` allows taken from either, then put onto the battlefield under that player's
/// control. Nothing is asked when both zones are empty. Unification and Bonny Pall, Clearcutter print it.
pub fn may_put_from_hand_or_graveyard_onto_battlefield(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    selection: crate::select::Selection,
) -> Result<Option<ObjectId>, Suspend> {
    put_from_hand_or_graveyard(g, player, source, false, selection)
}

/// `may_put_from_hand_or_graveyard_onto_battlefield` for "... onto the battlefield tapped" (CR 614.1c). Dread Tiller prints it.
pub fn may_put_from_hand_or_graveyard_onto_battlefield_tapped(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    selection: crate::select::Selection,
) -> Result<Option<ObjectId>, Suspend> {
    put_from_hand_or_graveyard(g, player, source, true, selection)
}

fn put_from_hand_or_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    tapped: bool,
    selection: crate::select::Selection,
) -> Result<Option<ObjectId>, Suspend> {
    let mut shown = g.state().zone(Zone::hand(player)).to_vec();
    shown.extend(g.state().graveyard_cards(player));
    let chosen = choose::select(g, player, source, Purpose::PutOntoBattlefield, shown, selection)?;
    match chosen.first() {
        Some(&card) => Ok(Some(g.put_onto_battlefield(card, player, tapped)?)),
        None => Ok(None),
    }
}

/// `may_put_onto_battlefield` with the card judged as an object in the hand, so what only the game can say (`Query::mana_value`:
/// X is 0 in a hand, a Room's halves together, CR 107.3b, 202.3) can decide it: "you may put a creature card with mana value 3
/// or less from your hand onto the battlefield". Curzon Dax, Bound by Blood and Venom, Lethal Protector print it; the tapped
/// form is `may_put_onto_battlefield_tapped`.
pub fn may_put_onto_battlefield_judged(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    eligible: impl Fn(&dyn Game, ObjectId) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    put_from_hand(g, player, source, false, eligible)
}

/// `may_put_onto_battlefield` for "... from your hand onto the battlefield tapped" (CR 614.1c), the card judged as an object
/// in the hand, so what only the game can say (`Query::mana_value`: X is 0 in a hand, a Room's halves together, CR 107.3b, 202.3)
/// can decide it. Anticausal Vestige and Insidious Fungus print it.
pub fn may_put_onto_battlefield_tapped(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    eligible: impl Fn(&dyn Game, ObjectId) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    put_from_hand(g, player, source, true, eligible)
}

/// "You may put up to N cards from your hand onto the battlefield tapped", the cards `rule` selects (CR 608.2d, 614.1c):
/// the cards are chosen together and put all at once, so what an entering card turns on is not seen by the choice (CR 101.4,
/// 608.2). A card put this way is not played, so it uses no land play (CR 305.2). Lt. Arex, Ever-Adapting prints it, of three
/// land cards (`select::land_cards(select::up_to(3))`).
pub fn may_put_up_to_onto_battlefield_tapped(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    rule: Selection,
) -> Result<Vec<ObjectId>, Suspend> {
    put_up_to_from_hand(g, player, source, rule, true)
}

/// `may_put_up_to_onto_battlefield_tapped` for "You may put up to N cards from your hand onto the battlefield" (CR 608.2d, 101.4):
/// the cards `rule` selects, chosen together from the whole hand and put onto the battlefield untapped all at once. Smuggler's
/// Surprise prints it, of two creature cards (`select::creature_cards(select::up_to(2))`); Tooth and Nail, The World Spell and
/// Ugin, the Spirit Dragon print the same instruction.
pub fn may_put_up_to_onto_battlefield(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection) -> Result<Vec<ObjectId>, Suspend> {
    put_up_to_from_hand(g, player, source, rule, false)
}

/// `may_put_up_to_onto_battlefield` for "[You may] put up to `N` creature cards from your hand onto the battlefield" as an effect's
/// whole instruction. Smuggler's Surprise and Tooth and Nail (two) print it.
pub fn put_up_to_creature_cards_onto_battlefield<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_put_up_to_onto_battlefield(g, item.controller, item.object, crate::select::creature_cards(crate::select::up_to(N)))?;
    Ok(())
}

fn put_up_to_from_hand(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection, tapped: bool) -> Result<Vec<ObjectId>, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::select(g, player, source, Purpose::PutOntoBattlefield, hand, rule)?;
    let cards: Vec<(ObjectId, PlayerId, bool)> = chosen.iter().map(|&c| (c, player, tapped)).collect();
    g.put_all_onto_battlefield_as(&cards)
}

/// `may_put_onto_battlefield_tapped` for "... from your hand onto the battlefield tapped and attacking" (CR 508.4): the card
/// enters attacking what its controller chooses (`combat::choose_attack_target`, asked after the card), or just tapped when there
/// is nothing to attack (CR 508.4: outside combat it is only tapped). The new object, or none if nothing was put. Kinscaer
/// Sentry, Preeminent Captain, Minion of the Mighty and Shadowfax, Lord of Horses print it.
pub fn may_put_onto_battlefield_attacking(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    eligible: impl Fn(&dyn Game, ObjectId) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    let Some(card) = choose_from_hand(g, player, source, eligible)? else {
        return Ok(None);
    };
    Ok(Some(put_tapped_and_attacking(g, card, player, source)?))
}

/// `card` onto the battlefield tapped and attacking what its controller chooses (CR 508.4), or just tapped when there is nothing
/// to attack (outside combat it is only tapped). The new object.
pub fn put_tapped_and_attacking(g: &mut dyn Game, card: ObjectId, player: PlayerId, source: ObjectId) -> Result<ObjectId, Suspend> {
    Ok(match crate::combat::choose_attack_target(g, player, source)? {
        Some(defender) => g.put_onto_battlefield_attacking(card, player, defender, &[])?,
        None => g.put_onto_battlefield(card, player, true)?,
    })
}

fn put_from_hand(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    tapped: bool,
    eligible: impl Fn(&dyn Game, ObjectId) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    let Some(card) = choose_from_hand(g, player, source, eligible)? else {
        return Ok(None);
    };
    Ok(Some(g.put_onto_battlefield_by(card, player, tapped, player)?))
}

fn choose_from_hand(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    eligible: impl Fn(&dyn Game, ObjectId) -> bool,
) -> Result<Option<ObjectId>, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let eligible: Vec<ObjectId> = hand.iter().copied().filter(|&c| eligible(&*g, c)).collect();
    Ok(choose::cards_from(g, player, source, Purpose::PutOntoBattlefield, hand, eligible, 1, true)?.first().copied())
}

/// "As this enters, look at an opponent's hand, then choose any card name." (CR 614.12a, 201.4): the opponent is chosen first
/// and the hand looked at, then the name; the name is left in `entering.chosen_card`. An unscripted player names the costliest
/// nonland card in the hand looked at. Anointed Peacekeeper and Sorcerous Spyglass print it.
pub fn look_at_an_opponents_hand_then_choose_a_name(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let you = entering.controller;
    let source = entering.object;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let Some(opponent) = choose::player(g, you, source, opponents, "LookAtHand", 0)? else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(opponent)).to_vec();
    let mut suggestion: Option<(u32, CardId)> = None;
    for &card in &hand {
        let id = g.chars(card).card;
        let def = g.card(id);
        if !def.is(CardType::Land) && suggestion.is_none_or(|(value, _)| def.cost.mana_value() > value) {
            // A split card has two names and a player names one of them (CR 709.4a): its left half's.
            let named = def.split.map_or(id, |(left, _)| g.card_id(left));
            suggestion = Some((def.cost.mana_value(), named));
        }
    }
    if let Answer::Name(name) = g.ask(you, RequestKind::ChooseName { source, looked_at: hand, suggestion: suggestion.map(|s| s.1), kind: NameKind::ANY })? {
        entering.chosen_card = name;
    }
    Ok(())
}

/// "Exile all [the] cards from your hand, then draw that many cards. Until the end of your next turn, you may play cards exiled
/// this way." The hand leaves together (CR 406.2, 101.4), face up; "that many" is the number of cards that really reached exile
/// (a replacement may send one elsewhere), and each of those may be played - cast, or played as the land for the turn
/// (CR 305.1) - until the cleanup step of its controller's next turn (CR 514.2). An empty hand exiles nothing and draws nothing.
/// Hex Magic and Invasion of Kaldheim print it.
pub fn exile_your_hand_draw_that_many_and_may_play_the_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let grant = PlayGrant { lands: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST };
    let mut exiled = 0;
    for card in g.exile_all(&hand) {
        if g.obj(card).zone.is(ZoneKind::Exile) {
            g.allow_play(card, you, grant);
            exiled += 1;
        }
    }
    g.draw(you, exiled);
    Ok(())
}

/// "Discard up to `most` cards, then draw that many cards" (CR 701.9, 121.1): the player chooses up to `most` cards of their hand
/// (none included; no question for an empty hand), they are discarded together, then they draw as many cards as they chose -
/// the number chosen, not the number a replacement let go to the graveyard. Tersa Lightshatter and Joshua, Phoenix's Dominant
/// print it.
pub fn discard_up_to_then_draw(g: &mut dyn Game, player: PlayerId, source: ObjectId, most: u32) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::select(g, player, source, Purpose::Discard, hand, crate::select::cards(crate::select::up_to(most)))?;
    if chosen.is_empty() {
        return Ok(());
    }
    g.discard_together(&chosen);
    g.draw(player, chosen.len() as u32);
    Ok(())
}

/// The card a discard event names and what it is - "an opponent discards a land card" (Aclazotz, Deepest Betrayal), "for
/// each nonland card discarded this way" (Seasoned Pyromancer) - read where it went (CR 701.9a): none when the event is no
/// discard, and no characteristics when a replacement put it into a hidden zone unrevealed, where every value of them is
/// undefined (CR 701.9c), so it is no card of any type, nonland included. `event` is the trigger's own, or a discard's
/// record from the history.
pub fn discarded_card(q: &dyn Query, event: &Event) -> Option<(ObjectId, Option<Chars>)> {
    match *event {
        Event::Discarded { card, undefined, .. } => Some((card, (!undefined).then(|| q.chars(card)))),
        _ => None,
    }
}

/// The discard record of `card`, the object a discard put where it went (`Game::discard_together`'s result), for
/// `discarded_card`.
pub fn discard_of<'a>(q: &'a dyn Query, card: ObjectId) -> Option<&'a Event> {
    q.history().select(EventQuery::kind(EventMask::DISCARDED).object(card)).next_back().map(|r| &r.event)
}

/// What a card a discard put where it went is (`Game::discard_together`'s result), by its discard's record
/// (`discarded_card`): none when it is undefined (CR 701.9c), or no discard put it there.
pub fn discarded_chars(q: &dyn Query, card: ObjectId) -> Option<Chars> {
    discard_of(q, card).and_then(|e| discarded_card(q, e)).and_then(|(_, chars)| chars)
}

/// "The discarded card" of an activated ability whose cost discards one (CR 602.2b, 608.2h): the cards discarded for `part` of what this
/// activation cost, each the object its discard put where it went, with what it is there (`discarded_chars`). A card whose
/// characteristics are undefined is left out, as it is no card of any type or mana value (CR 701.9c). Lands' Edge (a land card), Moria
/// Scavenger (a creature card) and Hisoka, Minamo Sensei (its mana value) print it.
pub fn cards_discarded_to_pay(q: &dyn Query, item: &StackItem, part: CostPart) -> Vec<(ObjectId, Chars)> {
    q.history()
        .ability_cost_objects(item.serial, part)
        .filter_map(|paid| q.obj(paid).became)
        .filter_map(|card| discarded_chars(q, card).map(|chars| (card, chars)))
        .collect()
}

/// "[You may] exile a [kind of] card from your hand" as an ability resolves, the card exiled with the ability's source so the
/// abilities linked to this one find it (CR 607.2a, `exiled_with`): `rule` says the kind and how many - up to one for "you may",
/// exactly one for "exile a card". The choice is over the whole hand, asked whenever it holds a card, so being asked tells the
/// other players nothing of what is in it (CR 400.2); with no card that qualifies nothing is chosen and nothing is exiled. "Your"
/// is the controller of the ability, not the owner. The objects the cards became in exile. Chrome Mox (a nonartifact, nonland
/// card) and Isochron Scepter (an instant card with mana value 2 or less) print it on an enters trigger, Ice Cauldron (a nonland
/// card) on an activated ability, and All Good Things... (any card, not optional) on its chapters.
pub fn exile_from_your_hand_with(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<Vec<ObjectId>, Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let cards = choose::select(g, item.controller, item.object, Purpose::Exile, hand, rule)?;
    Ok(g.exile_with(&cards, g.linked(item), false))
}

/// "Each card type among cards discarded this way" (CR 205.2a, `discarded_chars`): how many card types the cards a discard put
/// where they went have between them, each counted once however many cards have it. A card with no defined characteristics (put
/// into a hidden zone unrevealed, CR 701.9c) has no type. Occult Epiphany and Kefka, Court Mage print it.
pub fn card_types_among_discarded(q: &dyn Query, cards: &[ObjectId]) -> usize {
    let known: Vec<Chars> = cards.iter().filter_map(|&c| discarded_chars(q, c)).collect();
    CardType::ALL.iter().filter(|&&kind| known.iter().any(|c| c.is(kind))).count()
}

/// "A nonland card discarded this way" (`discarded_chars`): an undefined card is no nonland card (CR 701.9c). Connive (CR
/// 701.50a), Seasoned Pyromancer, Seasoned Cryomancer, Glacial Dragonhunt and Garruk, Veiled Butcher ask it.
pub fn discarded_nonland_card(q: &dyn Query, card: ObjectId) -> bool {
    discarded_chars(q, card).is_some_and(|chars| !chars.is(CardType::Land))
}

/// "Whenever you discard a card, you may exile that card from your graveyard. If you do, you may play that card [until ...]"
/// (CR 701.9a, 400.7, 601.3, 305.1), as the discard's trigger resolves: `item.subject` is the discarded card, asked about only
/// while it is still in its controller's graveyard, a card that has left being a new object (CR 400.7). What is exiled may be
/// played for `expiry`, a land too (`PlayGrant::lands`), the play the exile made. Moonstone, Harsh Mistress ("until the end of
/// your next turn") and Containment Construct ("this turn") print it; `question` is the card's own words for asking.
pub fn may_exile_discarded_card_to_play(
    g: &mut dyn Game,
    item: &StackItem,
    question: &'static Question,
    expiry: Expiry,
) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    if !is_live(g, card) || g.obj(card).zone != Zone::graveyard(item.controller) {
        return Ok(());
    }
    if crate::effects::ask_may(g, item.controller, item.object, Purpose::Ask(question))? {
        let exiled = g.exile(card);
        g.allow_play(exiled, item.controller, PlayGrant { lands: true, expiry, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "Reveal any number of [`color`] cards in your hand" (CR 701.20a), and how many were revealed: none, some or all, chosen as the
/// spell resolves (CR 608.2d). The color is read through the words of the spell's text (CR 612.2). The choice is over the whole
/// hand, so being asked tells the other players nothing of what is in it (CR 400.2). Scent of Ivy and Scent of Nightshade print
/// it, as do Jasmine Seer, Scent of Brine, Scent of Cinder and Scent of Jasmine.
pub fn reveal_any_number_of_color(g: &mut dyn Game, item: &StackItem, color: Color) -> Result<i32, Suspend> {
    let color = g.words(item.object).color(color);
    let called = match color {
        Color::White => "white",
        Color::Blue => "blue",
        Color::Black => "black",
        Color::Red => "red",
        Color::Green => "green",
    };
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let rule = crate::select::cards(crate::select::ANY_NUMBER).with(crate::select::of_color(color)).called(called);
    let revealed = choose::select(g, item.controller, item.object, Purpose::Reveal, hand, rule)?;
    g.reveal(item.controller, &revealed);
    Ok(revealed.len() as i32)
}

/// "Reveal any number of [`color`] cards in your hand. Target creature gets +X/+X until end of turn, where X is the number of cards
/// revealed this way" (`each` 1) or "-X/-X" (`each` -1) (CR 608.2c, 611.2a): `reveal_any_number_of_color`, then the pump; with the
/// target illegal nothing is revealed (CR 608.2b). Ivy Seer and Scent of Ivy print the first, Nightshade Seer and Scent of
/// Nightshade the second.
pub fn reveal_any_number_of_color_and_target_creature_gets(g: &mut dyn Game, item: &StackItem, color: Color, each: i32) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = reveal_any_number_of_color(g, item, color)? * each;
    g.end_sentence();
    crate::pump(g, item.object, creature, x, x);
    Ok(())
}

/// "[You may] put a creature card and/or a land card from your hand onto the battlefield" (CR 608.2d, 110.2a, 101.4) for the
/// spell's or ability's controller: up to one of each, both chosen with the hand in view before either moves, and put onto the
/// battlefield together, so each sees the other enter. A card that is both (Dryad Arbor) can be the creature or the land but not
/// both. Michelangelo, Improviser and Yuna's Decision print it.
pub fn may_put_a_creature_card_and_or_a_land_card_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let hand = g.state().zone(Zone::hand(you)).to_vec();
    let chosen = choose::a_creature_card_and_or_a_land_card(g, you, item.object, Purpose::PutOntoBattlefield, hand)?;
    let entering: Vec<(ObjectId, PlayerId)> = chosen.into_iter().map(|card| (card, you)).collect();
    g.put_all_onto_battlefield(&entering)?;
    Ok(())
}
