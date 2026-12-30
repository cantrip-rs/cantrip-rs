//! Shared mechanics (docs/engine-design.md, "Layers"): code that is the same across cards and differs only in
//! their data. Built from `cantrip-api` alone. Admission is CLAUDE.md's test: a second printed card would use it
//! exactly as written.

pub mod adapt;
pub mod affinity;
pub mod afflict;
pub mod afterlife;
pub mod amass;
pub mod amplify;
pub mod ascend;
pub mod assist;
pub mod assimilate;
pub mod attach;
pub mod aura_swap;
pub mod attractions;
pub mod bargain;
pub mod balance;
pub mod banding;
pub mod behold;
pub mod blight;
pub mod blitz;
pub mod bloodrush;
pub mod bestow;
pub mod boast;
pub mod bolster;
pub mod battle_cry;
pub mod battlefront;
pub mod awaken;
pub mod backup;
pub mod beam_me_up;
pub mod dash;
pub mod emerge;
pub mod discover;
pub mod combat;
pub mod companion;
pub mod compleated;
pub mod conspire;
pub mod convert;
pub mod convoke;
pub mod copy;
pub mod counters;
pub mod cumulative_upkeep;
pub mod day_night;
pub mod detain;
pub mod cycling;
pub mod cost_reduction;
pub mod channel;
pub mod class;
pub mod clash;
pub mod choose;
pub mod casualty;
pub mod cast_from_your_graveyard;
pub mod cipher;
pub mod chosen_type;
pub mod hand;
pub mod party;
pub mod players;
pub mod poison;
pub mod snow;
pub mod populate;
pub mod history;
pub mod library;
pub mod impending;
pub mod firebending;
pub mod first_draw_reveal;
pub mod flash_cost;
pub mod flashback;
pub mod harmonize;
pub mod flurry;
pub mod gift;
pub mod goad;
pub mod graft;
pub mod goyf;
pub mod gravestorm;
pub mod graveyards;
pub mod greatest_power;
pub mod greatest_toughness;
pub mod harness;
pub mod haunt;
pub mod hexproof_from;
pub mod keep_creatures;
pub mod job_select;
pub mod jump_start;
pub mod hideaway_play;
pub mod play_during_resolution;
pub mod cleave;
pub mod clockwork;
pub mod craft;
pub mod meld;
pub mod crew;
pub mod collect_evidence;
pub mod tap_for_power;
pub mod tempting_offer;
pub mod coven;
pub mod devoid;
pub mod double;
pub mod devotion;
pub mod doctors_companion;
pub mod domain;
pub mod dredge;
pub mod earthbend;
pub mod echo;
pub mod empower;
pub mod endure;
pub mod enduring;
pub mod enlist;
pub mod entwine;
pub mod escalate;
pub mod epic;
pub mod fabricate;
pub mod fading;
pub mod face_down_pile;
pub mod ferocious;
pub mod face_down;
pub mod fight;
pub mod escape;
pub mod exile_for_less;
pub mod eternalize;
pub mod excess;
pub mod exert;
pub mod expend;
pub mod exchange;
pub mod evoke;
pub mod for_mirrodin;
pub mod forage;
pub mod delayed;
pub mod demonstrate;
pub mod effects;
pub mod energy;
pub mod forecast;
pub mod foretell;
pub mod freerunning;
pub mod frenzy;
pub mod kicker;
pub mod kinship;
pub mod learn;
pub mod level_up;
pub mod living_metal;
pub mod lore;
pub mod join_forces;
pub mod lands;
pub mod land_until_cast;
pub mod lasting_rules;
pub mod mana;
pub mod mana_value_x;
pub mod manifest;
pub mod manifest_dread;
pub mod cloak;
pub mod disguise;
pub mod disturb;
pub mod megamorph;
pub mod morph;
pub mod madness;
pub mod mayhem;
pub mod max_speed;
pub mod miracle;
pub mod melee;
pub mod mentor;
pub mod monarch;
pub mod monstrosity;
pub mod more_than_meets_the_eye;
pub mod mutate;
pub mod myriad;
pub mod exploit;
pub mod extort;
pub mod evolve;
pub mod mobilize;
pub mod next_creature_counter;
pub mod night;
pub mod ninjutsu;
pub mod offering;
pub mod offspring;
pub mod opponent_gains_life;
pub mod outlaw;
pub mod outside;
pub mod opening_hand;
pub mod persist;
pub mod riot;
pub mod bloodthirst;
pub mod rooms;
pub mod umbra_armor;
pub mod undaunted;
pub mod unleash;
pub mod embalm;
pub mod encore;
pub(crate) mod copy_from_graveyard;
pub mod undying;
pub(crate) mod returns_with_counter;
pub mod overload;
pub mod paradigm;
pub mod parley;
pub mod partner_with;
pub mod plot;
pub mod power_up;
pub mod poisonous;
pub mod prepare;
pub mod prototype;
pub mod prevention;
pub mod absorb;
pub mod processors;
pub mod protection;
pub mod prowl;
pub mod rad;
pub mod radiance;
pub mod raid;
pub mod ravenous;
pub mod recover;
pub mod recruit;
pub mod reconfigure;
pub mod redirection;
pub mod regenerate;
pub mod renown;
pub mod saddle;
pub mod seek_out;
pub mod select;
pub mod soulbond;
pub mod soulshift;
pub mod replicate;
pub mod retrace;
pub mod reveal_cost;
pub mod ripple;
pub mod replacements;
pub mod statics;
pub mod station;
pub mod storied;
pub mod roll_table;
pub mod storm;
pub mod strive;
pub mod spree;
pub mod start_your_engines;
pub mod tiered;
pub mod time_travel;
pub mod tribute;
pub mod triple;
pub mod sneak;
pub mod solved;
pub mod spectacle;
pub mod surge;
pub mod sweep;
pub mod spent;
pub mod suspend;
pub mod support;
pub mod teamwork;
pub mod typecycling;
pub mod scavenge;
pub mod reinforce;
pub mod scarab;
pub mod transmute;
pub mod transfigure;
pub mod unearth;
pub mod triggers;
pub mod warp;
pub mod weaken_attackers;
pub mod web_slinging;
pub mod werewolves;
pub mod targets;
pub mod text_change;
pub mod the_ring;
pub mod tokens;
pub mod training;
pub mod modified;
pub mod modular;
pub mod outlast;
pub mod increment;
pub mod ingest;
pub mod its_mana_cost;
pub mod champion;
pub mod provoke;
pub mod flanking;
pub mod rampage;
pub mod bushido;
pub mod dethrone;
pub mod devour;
pub mod sunburst;
pub mod spore;
pub mod tide;
pub mod untap;
pub mod vanishing;
pub mod villainous;
pub mod vivid;
pub mod vote;

use cantrip_api::*;

/// "The number of creature types among non-Borg creatures you control" (CR 205.3m): each creature type is counted
/// once if at least one creature `player` controls has it. A creature with the Borg type is excluded altogether.
/// Borg is read through `source`'s words (CR 612.2). Captain Jonathan Archer, Hoshi Sato, Exolinguist and Infinite
/// Diversity print it.
pub fn creature_types_among_non_borg(q: &dyn Query, source: ObjectId, player: PlayerId) -> usize {
    let borg = q.words(source).subtype(Subtype::Borg);
    let creatures: Vec<ObjectId> = q
        .permanents_of(player)
        .into_iter()
        .filter(|&id| q.chars(id).is(CardType::Creature) && !q.chars(id).has_subtype(borg))
        .collect();
    creature_types_among(q, &creatures)
}

/// "Each creature type among" `creatures` (CR 205.3m, 702.73a): each type is counted once if one of them has it as they are now, so a
/// changeling alone is every creature type. `creature_types_among_non_borg` and Valiant Changeling ask it.
pub fn creature_types_among(q: &dyn Query, creatures: &[ObjectId]) -> usize {
    let types: Vec<SubtypeSet> = creatures.iter().map(|&id| q.chars(id).subtypes).collect();
    Subtype::CREATURE_TYPES.iter().filter(|&&kind| types.iter().any(|set| set.has(kind))).count()
}

/// "The greatest number of creatures you control that have a creature type in common" (CR 205.3m, 702.73a): each creature type is
/// counted among the creatures `player` controls that have it as they are now, a changeling (every creature type) in each, and the
/// largest count wins (the ruling of 2025-11-14: always the greatest number possible). A creature that shares with no other is a
/// group of one; none means 0. White Lotus Tile and Basalt Ravager print it; Littjara Kinseekers asks whether it is three or more.
pub fn greatest_number_sharing_a_creature_type(q: &dyn Query, player: PlayerId) -> u32 {
    let creatures: Vec<SubtypeSet> =
        q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).map(|id| q.chars(id).subtypes).collect();
    Subtype::CREATURE_TYPES.iter().map(|&t| creatures.iter().filter(|s| s.has(t)).count() as u32).fold(0, u32::max)
}

/// "The total power of creatures you control" (CR 208.1, 613.4): the current, modified power of every creature `player`
/// controls, attacking or not, added up. Negative powers subtract from the total (CR 107.1b), so it can be below zero.
/// Ghalta, Primal Hunger reduces its cost by it; `creatures_have_total_power_at_least` compares it.
pub fn total_power_of_creatures_you_control(q: &dyn Query, player: PlayerId) -> i64 {
    total_of_creatures_you_control(q, player, |c| c.power)
}

/// "The total toughness of creatures you control" (CR 208.1, 613.4): the current, modified toughness of every creature `player`
/// controls, attacking or not, added up. Negative toughness subtracts from the total (CR 107.1b), so it can be below zero.
/// Orysa, Tide Choreographer and The Pride of Hull Clade reduce their cost by it.
pub fn total_toughness_of_creatures_you_control(q: &dyn Query, player: PlayerId) -> i64 {
    total_of_creatures_you_control(q, player, |c| c.toughness)
}

/// One characteristic of every creature `player` controls, added up: the body of `total_power_of_creatures_you_control` and
/// `total_toughness_of_creatures_you_control`.
fn total_of_creatures_you_control(q: &dyn Query, player: PlayerId, stat: fn(&Chars) -> Option<i32>) -> i64 {
    q.permanents_of(player)
        .into_iter()
        .map(|id| q.chars(id))
        .filter(|c| c.is(CardType::Creature))
        .map(|c| i64::from(stat(&c).unwrap_or(0)))
        .sum()
}

/// "Creatures you control have total power N or greater" (CR 208.1, 613.4): `total_power_of_creatures_you_control` is at
/// least `minimum`. Cantankerous Captain checks after its pump resolves; Hologram Janeway checks only when you attack
/// (`AbilityDef::only_if`, not an intervening "if", CR 603.4).
pub fn creatures_have_total_power_at_least(q: &dyn Query, player: PlayerId, minimum: i32) -> bool {
    total_power_of_creatures_you_control(q, player) >= i64::from(minimum)
}

/// "While creatures you control have total power `N` or greater" as a condition of an ability (CR 208.1, 613.4):
/// `creatures_have_total_power_at_least` for the ability's controller. As `AbilityDef::only_if` it is read only as the
/// trigger event happens and not again as the ability resolves (CR 508.3d, 603.2, not an intervening "if"); as
/// `AbilityDef::condition` it is the intervening "if" (CR 603.4). Kirk, Commanding Officer, Hologram Janeway, Laan
/// Noonien Singh, Una Chin-Riley, Tactical Officer and Worf, Honor-Bound Warrior print it on "you attack"; Surrak, the
/// Hunt Caller prints it as an intervening "if" at the beginning of combat.
pub fn your_creatures_have_total_power_at_least<const N: i32>(q: &dyn Query, asker: &Asker) -> bool {
    creatures_have_total_power_at_least(q, asker.controller, N)
}

/// "Activate only during your turn" (CR 602.5b), and "if it's your turn" on an alternative cost (CR 118.9): the
/// ability's or spell's controller is the active player. Wishclaw Talisman, Vivi Ornitier, Sundial of the Infinite and
/// Mine Collapse print it.
pub fn your_turn(q: &dyn Query, asker: &Asker) -> bool {
    q.state().turn.active == asker.controller
}

/// "If it's not your turn" (CR 118.9 for an alternative cost, CR 603.4 for an intervening "if"): the ability's or spell's
/// controller is not the active player. Force of Negation, Force of Vigor and Force of Virtue print it on an alternative cost;
/// Lighthouse Chronologist prints it as an intervening "if" on each end step. "Activate only during an opponent's turn" (CR 602.5b),
/// which Lavinia, Foil to Conspiracy prints, is the same question: the active player is you or an opponent.
pub fn not_your_turn(q: &dyn Query, asker: &Asker) -> bool {
    !your_turn(q, asker)
}

/// "If there are four or more card types among cards in your graveyard" (delirium, an ability word, CR 207.2c) as an intervening "if"
/// (CR 603.4), asked as the ability would trigger and again as it resolves, or as an activation restriction (CR 602.5b), asked only as
/// the ability is activated: the ability's controller has delirium (`delirium`). Fear of Missing Out and Omnivorous Flytrap (triggered),
/// Shifting Woodland and Balustrade Wurm (activated) print it.
pub fn you_have_delirium(q: &dyn Query, asker: &Asker) -> bool {
    delirium(q, asker.controller)
}

/// "If you have the city's blessing" (CR 702.131, 603.4, 602.5b), as a triggered ability's condition or an activation restriction: the asking
/// ability's controller has it, for the rest of the game once ascend has given it (CR 702.131c). Twilight Prophet and Timestream
/// Navigator print it.
pub fn you_have_the_citys_blessing(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).citys_blessing
}

/// "This creature has a +1/+1 counter on it" (CR 122.1, 602.5b, 603.4) as an ability's condition, whatever put the counter there.
/// Skarrgan Hellkite may activate only then, and Ingenious Prodigy's upkeep trigger and graft's trigger ask it.
pub fn this_has_a_plus_one_counter(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::PlusOne) > 0
}

/// "Activate only during your upkeep" (CR 602.5b): the ability's controller is the active player and the step is the
/// upkeep. Life Chisel and Life Matrix print it, and every forecast ability has it (CR 702.57b, `forecast`).
pub fn your_upkeep(q: &dyn Query, asker: &Asker) -> bool {
    q.state().turn.active == asker.controller && q.state().turn.step() == Step::Upkeep
}

/// "Only during an opponent's upkeep" (CR 601.3, 602.5b) as an ability's condition or a spell's: the active player is an opponent
/// of its controller and the step is the upkeep. Festival (the spell) and Trade Caravan (its ability) print it.
pub fn an_opponents_upkeep(q: &dyn Query, asker: &Asker) -> bool {
    let turn = &q.state().turn;
    turn.step() == Step::Upkeep && q.state().opponents(asker.controller).any(|opponent| opponent == turn.active)
}

/// A player chooses `count` cards of their hand (all of it if they have fewer) and discards them together
/// (CR 701.9). Asked even when the choice is forced, except of an empty hand.
pub fn discard_chosen(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: u32) -> Result<Vec<ObjectId>, Suspend> {
    let chosen = choose_from_hand(g, player, source, count)?;
    g.discard_together(&chosen);
    Ok(chosen)
}

/// "Whenever this creature deals combat damage to a player, that player discards that many cards" (CR 510.2, 701.9a): the player
/// the damage was dealt to (the trigger's subject) discards as many cards as it was dealt. Needle Specter, Dreamstealer and Jagged
/// Poppet print it.
pub fn that_player_discards_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    discard_chosen(g, player, item.object, item.matched_damage_amount())?;
    Ok(())
}

/// "A player exiles `count` cards from their hand" (CR 406.2, 608.2c): they choose them (all of the hand if it has fewer),
/// asked even when the choice is forced except of an empty hand, and they are exiled together. The cards chosen. Ruthless
/// Negotiation (one) and Perfect Intimidation (two) print it.
pub fn exile_chosen_from_hand(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: u32) -> Result<Vec<ObjectId>, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = choose::cards(g, player, source, Purpose::Exile, hand, count, false)?;
    g.exile_all(&chosen);
    Ok(chosen)
}

/// "Target opponent exiles `N` cards from their hand" for the first target, a player (CR 608.2d): the player chooses them
/// (`exile_chosen_from_hand`), and nothing happens if they are no longer a legal target as it resolves (CR 608.2b). Perfect
/// Intimidation and Vessel of Malignity print it for two cards, Mindmelter, Skullcap Snail and Unscrupulous Agent for one.
pub fn first_target_exiles_from_hand<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = targets::player(g, item, 0) {
        exile_chosen_from_hand(g, player, item.object, N)?;
    }
    Ok(())
}

/// "Each opponent exiles a card from their hand" (CR 101.4, 608.2d): each opponent of `controller` still in the game, in turn
/// order from the active player, chooses a card of their own hand (nothing is asked of an empty hand), then every chosen card
/// is exiled together. The cards as they are now, one a replacement sent elsewhere among them (CR 614.1a). Lightstall
/// Inquisitor and Mindleech Ghoul print it.
pub fn each_opponent_exiles_a_card_from_hand(g: &mut dyn Game, controller: PlayerId, source: ObjectId) -> Result<Vec<ObjectId>, Suspend> {
    let chosen = each_opponent_chooses_a_card_in_hand_to_exile(g, controller, source)?;
    Ok(g.exile_all(&chosen))
}

/// The choice of `each_opponent_exiles_a_card_from_hand` without the exile, for an exile with a duration or a link: the cards
/// chosen (CR 101.4). Intellect Devourer exiles them until it leaves the battlefield.
pub fn each_opponent_chooses_a_card_in_hand_to_exile(g: &mut dyn Game, controller: PlayerId, source: ObjectId) -> Result<Vec<ObjectId>, Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != controller).collect();
    let mut chosen = Vec::new();
    players::each_in_turn(g, &opponents, |g, opponent| {
        let hand = g.state().zone(Zone::hand(opponent)).to_vec();
        chosen.extend(choose::card(g, opponent, source, Purpose::Exile, hand)?);
        Ok(())
    })?;
    Ok(chosen)
}

/// The cards a player chooses from their own hand for a discard, without discarding them yet.
pub fn choose_from_hand(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: u32) -> Result<Vec<ObjectId>, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    choose::cards(g, player, source, Purpose::Discard, hand, count, false)
}

/// "Each [of these players] discards a card" (CR 701.9, 101.4): `each_discards_cards` of one. The cards discarded.
/// `effects::each_player_discards_a_card` and `effects::each_opponent_discards_a_card` are this for every player and for each
/// opponent; Fanatic of the Harrowing and Kefka, Court Mage read which cards went.
pub fn each_discards_a_card(g: &mut dyn Game, players: &[PlayerId], source: ObjectId) -> Result<Vec<ObjectId>, Suspend> {
    each_discards_cards(g, players, source, 1)
}

/// "Each [of these players] discards `count` cards" (CR 701.9, 101.4): in the order given (turn order from the active player,
/// `apnap()`) each player still in the game chooses `count` cards from their hand, or all they have if fewer (nothing is asked of
/// an empty hand), then every chosen card is discarded together. The cards discarded. Garruk, Veiled Butcher and Let's Play a Game
/// (two each) print it, and Liliana of the Veil and Aclazotz, Deepest Betrayal through `each_discards_a_card`.
pub fn each_discards_cards(g: &mut dyn Game, players: &[PlayerId], source: ObjectId, count: u32) -> Result<Vec<ObjectId>, Suspend> {
    let mut chosen = Vec::new();
    players::each_in_turn(g, players, |g, player| {
        chosen.extend(choose_from_hand(g, player, source, count)?);
        Ok(())
    })?;
    Ok(g.discard_together(&chosen))
}

/// "Draw N cards. Then discard two cards unless you discard [a quality of card]" (CR 121.2, 608.2d): the choice of what to discard is
/// made with the drawn cards in hand (`discard_two_unless_discarding`, whose `labels` the card gives). Alpharael, Dreaming Acolyte
/// and Teferi Akosa of Zhalfir print it with two cards, Thirst for Identity and Winternight Stories with three.
pub fn draw_then_discard_two_unless_discarding(g: &mut dyn Game, item: &StackItem, count: u32, qualifies: fn(&Chars) -> bool) -> Result<(), Suspend> {
    g.draw(item.controller, count);
    discard_two_unless_discarding(g, item, &[item.controller], qualifies)?;
    Ok(())
}

/// "[Each of `players`] discards two cards unless they discard [a quality of card]" (CR 608.2d, 701.9, 101.4): in the order
/// given (turn order from the active player, `apnap()`), each player still in the game chooses; then every chosen card is
/// discarded together, and the cards discarded are returned. A player with a card in hand chooses between discarding one card
/// of the quality and discarding two cards of any kind (the card's `labels` 0 and 1 name the two answers, in that order); a
/// card of the quality may be one of the two. The choice is offered with no card of the quality in hand too, since offering
/// it only with one would tell the other seats it is there (CR 400.2): choosing the one card then discards the two.
///
/// The one card pays the "unless", a cost that specifies a characteristic of it (CR 118.12a): no replacement that would put
/// it into a hidden zone unrevealed is offered (CR 701.9c, `Game::discard_paying`). The two cards specify none. Steamcore
/// Scholar, Thirst for Identity, Winternight Stories and Bandit's Talent print it.
pub fn discard_two_unless_discarding(
    g: &mut dyn Game,
    item: &StackItem,
    players: &[PlayerId],
    qualifies: fn(&Chars) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let source = item.object;
    let (mut chosen, mut paying) = (Vec::new(), Vec::new());
    players::each_in_turn(g, players, |g, player| {
        let hand = g.state().zone(Zone::hand(player)).to_vec();
        let qualifying: Vec<ObjectId> = hand.iter().copied().filter(|&c| qualifies(&g.chars(c))).collect();
        // Asked of any hand with a card, so as not to tell the other seats whether it holds one of the quality (CR 400.2): with
        // none, the one card is not there to discard and the two are. Its answer is not told either, for the same reason
        // (`players::unannounced`): the cards then chosen are, face down (CR 101.4a).
        if !hand.is_empty() {
            let card = item.ability.card;
            let one = players::unannounced(g, |g| choose::one_of(g, player, source, vec![Label::Card(card, 0), Label::Card(card, 1)]))? == 0;
            if one && !qualifying.is_empty() {
                let one = choose::cards_from(g, player, source, Purpose::Discard, hand, qualifying, 1, false)?;
                paying.extend_from_slice(&one);
                chosen.extend(one);
                return Ok(());
            }
        }
        chosen.extend(choose_from_hand(g, player, source, 2)?);
        Ok(())
    })?;
    Ok(g.discard_paying(&chosen, &paying))
}

/// "[Player] discards `count` cards at random" (CR 701.9b; Hymn to Tourach, Mind Twist): select uniformly without
/// replacement through the engine's recorded random-choice API. A hand no larger than `count` leaves whole without
/// a random choice. All selected cards leave together, as one discard (CR 701.9a).
pub fn discard_at_random(g: &mut dyn Game, player: PlayerId, count: usize) {
    let cards = cards_at_random_from_hand(g, player, count);
    if !cards.is_empty() {
        g.discard_at_random(&cards, false);
    }
}

/// `count` cards of `player`'s hand chosen at random (CR 701.9b, 701.20a): uniformly without replacement, through the engine's
/// recorded random-choice API. A hand no larger than `count` is taken whole without a random choice. Hymn to Tourach and
/// Mind Twist discard them; Nebuchadnezzar reveals them.
pub fn cards_at_random_from_hand(g: &mut dyn Game, player: PlayerId, count: usize) -> Vec<ObjectId> {
    let mut hand = g.state().zone(Zone::hand(player)).to_vec();
    let count = hand.len().min(count);
    if count < hand.len() {
        for i in 0..count {
            let j = i + g.choose_at_random(hand.len() - i);
            hand.swap(i, j);
        }
    }
    hand.truncate(count);
    hand
}

/// "Target player sacrifices a creature of their choice" (CR 701.21a, 608.2b): the first target player, who chooses when they control more than one creature and has it taken without
/// asking when there is only one; the creatures that left (none if they control none, or the target is no longer legal). Only the player is targeted, so a creature's hexproof does not
/// matter. Tribute to Hunger and Cornered by Black Mages use what left.
pub fn first_target_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<LeftBattlefield, Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(LeftBattlefield::new(Vec::new(), Vec::new())) };
    sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature))
}

/// "Target player sacrifices a creature of their choice" (CR 701.21a) as an effect callback. Diabolic Edict, Crude Bent Blade and Gatekeeper of Malakir print it.
pub fn target_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_player_sacrifices_a_creature(g, item).map(drop)
}

/// "[Player] sacrifices a [kind]" (CR 701.21): chosen by that player when there is a choice, taken when there is not.
pub fn sacrifice_chosen(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: u32,
    kind: fn(&Chars) -> bool,
) -> Result<LeftBattlefield, Suspend> {
    let eligible: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| kind(&g.chars(id))).collect();
    sacrifice_one_of(g, player, source, count, eligible)
}

/// "Each opponent sacrifices `count` [kind] of their choice" (CR 701.21a, 101.4): in turn order from the active player,
/// each opponent chooses when there is a choice, all on the board as it is before anything is sacrificed, and then every
/// chosen permanent is sacrificed at once - so a later opponent's choice can't depend on an earlier one's sacrifice, and
/// "whenever a creature dies" sees them die together. `kind` is judged on the object as well as its characteristics, so it
/// can ask whether a permanent is a token. Portal to Phyrexia (three creatures), Sheoldred's Edict (a nontoken creature, a
/// creature token, a planeswalker) and Grave Pact ("each other player sacrifices a creature") print it.
pub fn each_opponent_sacrifices(
    g: &mut dyn Game,
    controller: PlayerId,
    source: ObjectId,
    count: u32,
    kind: fn(&dyn Query, ObjectId) -> bool,
) -> Result<(), Suspend> {
    each_opponent_sacrifices_choices(g, controller, source, count, kind).map(|_| ())
}

/// As `each_opponent_sacrifices`, returning who chose what (the old objects): an opponent missing from it sacrificed nothing,
/// having no permanent of the kind or being unable to be made to (CR 101.2), which "each opponent who can't" asks. Momentum
/// Breaker ("each opponent who can't discards a card") and Skull Storm ("each opponent who can't loses half their life")
/// print it.
pub fn each_opponent_sacrifices_choices(
    g: &mut dyn Game,
    controller: PlayerId,
    source: ObjectId,
    count: u32,
    kind: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<(PlayerId, ObjectId)>, Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p != controller).collect();
    sacrifice_together(g, &players, source, count, kind)
}

/// "Each player sacrifices `count` [kind] of their choice" (CR 701.21a, 101.4): as `each_opponent_sacrifices` but for every
/// player, the controller included, in turn order from the active player, each knowing the choices made before theirs
/// (CR 101.4b: each is told to every player as it is made, `sacrifice_together`). Returns who chose what (the old objects), so that
/// "if you sacrificed a creature this way" can look at it. Garruk, Veiled Butcher's -2 and Innocent Blood print it, and
/// Meathook Massacre II's "each player sacrifices X creatures of their choice" (CR 107.3), X what it was cast with.
pub fn each_player_sacrifices(
    g: &mut dyn Game,
    source: ObjectId,
    count: u32,
    kind: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<(PlayerId, ObjectId)>, Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    sacrifice_together(g, &players, source, count, kind)
}

/// "[Those players] each sacrifice `count` [kind] of their choice" (CR 701.21a, 101.4): as `each_opponent_sacrifices` but for
/// the players the card names, given in turn order from the active player (`GameState::apnap`): Priest of Forgotten Gods' "any
/// number of target players". Returns who chose what (the old objects).
pub fn each_of_players_sacrifices(
    g: &mut dyn Game,
    players: &[PlayerId],
    source: ObjectId,
    count: u32,
    kind: fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<(PlayerId, ObjectId)>, Suspend> {
    sacrifice_together(g, players, source, count, kind)
}

/// "Each opponent chooses [one permanent of each of `kinds`] from among the [`among`] permanents they control, then
/// sacrifices the rest" (CR 701.21a, 101.4): each opponent in turn order keeps one permanent of each kind, asked kind by
/// kind and in view of all their `among` permanents, unless they control no more than one of that kind. A permanent with
/// several of the types may be chosen for several (the rulings), and counts as kept for all of them. Everything an opponent
/// controls among `among` that was not kept is sacrificed, all of it together, after every opponent has chosen. Ajani,
/// Nacatl Pariah's back face (the artifact, creature, enchantment and planeswalker among their nonland permanents) and
/// Liliana, Dreadhorde General's -9 (each permanent type) print it.
pub fn each_opponent_keeps_one_of_each_type(
    g: &mut dyn Game,
    controller: PlayerId,
    source: ObjectId,
    kinds: &[CardType],
    among: fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != controller).collect();
    keep_one_of_each_type(g, &opponents, source, kinds, among)
}

/// "Each player chooses [one permanent of each of `kinds`] from among the [`among`] permanents they control, then sacrifices
/// the rest" (CR 701.21a, 101.4): `each_opponent_keeps_one_of_each_type` for every player. Cataclysmic Gearhulk and
/// Cataclysm print it.
pub fn each_player_keeps_one_of_each_type(
    g: &mut dyn Game,
    source: ObjectId,
    kinds: &[CardType],
    among: fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    keep_one_of_each_type(g, &players, source, kinds, among)
}

/// The choices and the sacrifice of the two above, for `players` in the order given.
fn keep_one_of_each_type(
    g: &mut dyn Game,
    players: &[PlayerId],
    source: ObjectId,
    kinds: &[CardType],
    among: fn(&Chars) -> bool,
) -> Result<(), Suspend> {
    each_keeps(g, players, among, |g, who, theirs| one_of_each_type(g, who, source, kinds, theirs))
}

/// `chooser`'s choice of one permanent of each of `kinds` from among `permanents`, asked kind by kind in view of all of them,
/// unless there is no more than one of that kind. A permanent with several of the types may be chosen for several (the
/// rulings). The chooser is most often the player who controls them; Mythos of Snapdax may have the caster choose for everyone.
pub fn one_of_each_type(
    g: &mut dyn Game,
    chooser: PlayerId,
    source: ObjectId,
    kinds: &[CardType],
    permanents: &[ObjectId],
) -> Result<Vec<ObjectId>, Suspend> {
    let mut kept: Vec<ObjectId> = Vec::new();
    for &kind in kinds {
        let eligible: Vec<ObjectId> = permanents.iter().copied().filter(|&id| g.chars(id).is(kind)).collect();
        if eligible.len() <= 1 {
            kept.extend(eligible);
            continue;
        }
        // Each question names the type it is for: one permanent may be offered under several types.
        let word = match kind {
            CardType::Artifact => "artifact",
            CardType::Battle => "battle",
            CardType::Creature => "creature",
            CardType::Enchantment => "enchantment",
            CardType::Land => "land",
            CardType::Planeswalker => "planeswalker",
            _ => "permanent",
        };
        kept.extend(choose::cards_from_kind(g, chooser, source, Purpose::Keep, word, permanents.to_vec(), eligible, 1, false)?);
    }
    Ok(kept)
}

/// "Each player chooses [some] from among the [`among`] permanents they control, then sacrifices the rest" (CR 701.21a, 101.4):
/// for each player in turn order from the active player, `keep` is given their `among` permanents and returns the ones kept;
/// what no one kept is sacrificed, all of it together, after every player has chosen. Razia's Purification (three permanents),
/// Global Ruin (a land of each basic land type), Stick Together (a party) and Mythos of Snapdax print it.
pub fn each_player_keeps(
    g: &mut dyn Game,
    among: fn(&Chars) -> bool,
    keep: impl FnMut(&mut dyn Game, PlayerId, &[ObjectId]) -> Result<Vec<ObjectId>, Suspend>,
) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    each_keeps(g, &players, among, keep)
}

/// `each_player_keeps` for `players` in the order given.
fn each_keeps(
    g: &mut dyn Game,
    players: &[PlayerId],
    among: fn(&Chars) -> bool,
    mut keep: impl FnMut(&mut dyn Game, PlayerId, &[ObjectId]) -> Result<Vec<ObjectId>, Suspend>,
) -> Result<(), Suspend> {
    let mut doomed = Vec::new();
    players::each_in_turn(g, players, |g, who| {
        let theirs: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| among(&g.chars(id))).collect();
        let kept = keep(g, who, &theirs)?;
        doomed.extend(theirs.into_iter().filter(|id| !kept.contains(id)).map(|id| (who, id)));
        Ok(())
    })?;
    g.sacrifice_each(&doomed);
    Ok(())
}

/// Each of `players` in the order given chooses what they sacrifice, all on the board as it is before anything is
/// sacrificed, and then the choices are sacrificed at once (CR 101.4, 701.21a). Each choice is told to every player as it
/// is made (`players::each_in_turn`), so a later player chooses knowing the earlier choices (CR 101.4b); one the rules make
/// for a player (no more permanents than they must sacrifice) asks nothing and is seen in the board. Returns the choices
/// that were sacrificed, with who made them: what a player chose who left the game while a later one was asked left with
/// them, and was not sacrificed (CR 800.4a).
fn sacrifice_together(
    g: &mut dyn Game,
    players: &[PlayerId],
    source: ObjectId,
    count: u32,
    kind: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<(PlayerId, ObjectId)>, Suspend> {
    let mut chosen = Vec::new();
    players::each_in_turn(g, players, |g, who| {
        let eligible: Vec<ObjectId> = g.permanents_of(who).into_iter().filter(|&id| kind(&*g, id)).collect();
        chosen.extend(chosen_to_sacrifice(g, who, source, count, eligible)?.into_iter().map(|id| (who, id)));
        Ok(())
    })?;
    let left = g.sacrifice_each(&chosen);
    chosen.retain(|(_, id)| left.permanents().contains(id));
    Ok(chosen)
}

/// "[Player] sacrifices `count` of `eligible`" (CR 701.21): the permanents the effect allows are decided by the caller (a
/// quality of the group, such as the greatest mana value among them), chosen by that player when there is a choice and all
/// of them taken when there are no more than `count`. `sacrifice_chosen` filters by kind; Break Under Pressure's "with the
/// greatest mana value among creatures and planeswalkers they control" cannot be a kind.
pub fn sacrifice_one_of(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: u32, eligible: Vec<ObjectId>) -> Result<LeftBattlefield, Suspend> {
    let chosen = chosen_to_sacrifice(g, player, source, count, eligible)?;
    Ok(g.sacrifice(player, &chosen))
}

/// "Sacrifice a non-[subtype] creature" (CR 701.21a, 205.3m) told to the resolving item's controller: one creature of their choice that
/// is not of `SUBTYPE`, the word read through the text of the face that asks (CR 612.2). They must if they can. What was sacrificed, for
/// "If you do". Dreadfeast Demon and Foul Rebirth (Promise of Aclazotz) print it ("non-Demon").
pub fn sacrifice_a_creature_not_of_subtype<const SUBTYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<LeftBattlefield, Suspend> {
    let asker = g.item_asker(item, item.controller);
    let mut eligible = g.permanents_of(item.controller);
    eligible.retain(|&id| targets::creature_not_of_subtype::<SUBTYPE>(&*g, &asker, Target::Object(id)));
    sacrifice_one_of(g, item.controller, item.object, 1, eligible)
}

/// What `player` will sacrifice of `eligible`: of those they can sacrifice (`Game::can_sacrifice`, CR 701.21a, 101.2 - "you can't try
/// to sacrifice [it], fail, and therefore ignore the effect"), all of them when there are no more than `count`, otherwise
/// `count` of their choice. Nothing is sacrificed yet, so that several players' choices can be sacrificed together (CR 101.4).
pub fn chosen_to_sacrifice(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: u32, eligible: Vec<ObjectId>) -> Result<Vec<ObjectId>, Suspend> {
    let eligible: Vec<ObjectId> = eligible.into_iter().filter(|&id| g.can_sacrifice(player, id)).collect();
    if eligible.len() <= count as usize {
        return Ok(eligible);
    }
    choose::cards(g, player, source, Purpose::Sacrifice, eligible, count, false)
}

/// What `player` will sacrifice for "sacrifices half the [kind] they control of their choice, rounded up (or down)" (CR 107.1a, 701.21a):
/// half of `counted`, all they control of the kind, those they can't be made to sacrifice counted among them, chosen from those they
/// can (`chosen_to_sacrifice`) - all of those when there are not that many (CR 101.2). Nothing is sacrificed yet, so that several players'
/// choices, or a later step, can be done together (CR 101.4). Pox Plague ("permanents ... round down"), Zodiark, Umbral God (non-God
/// creatures, rounded down) and Rush of Dread (creatures, rounded up) print it.
pub fn half_chosen_to_sacrifice(g: &mut dyn Game, player: PlayerId, source: ObjectId, counted: Vec<ObjectId>, round_up: bool) -> Result<Vec<ObjectId>, Suspend> {
    let half = (counted.len() + usize::from(round_up)) / 2;
    chosen_to_sacrifice(g, player, source, half as u32, counted)
}

/// "if this [permanent] is untapped" as an intervening condition (CR 603.4): the ability's source is untapped as the trigger
/// is checked and again as it resolves, read from its last status if it has left (CR 608.2h). Genesis Chamber and Howling Mine
/// print it.
pub fn source_is_untapped(q: &dyn Query, asker: &Asker) -> bool {
    !q.obj(asker.source).tapped
}

/// "An untapped creature you control" as the permanents a cost taps (CR 118.3): `TAP_AN_UNTAPPED_CREATURE` taps one, Group Project's
/// flashback (`tap_untapped(3, ..)`) three. A creature that came under your control this turn counts (CR 302.6 limits only {T}).
pub fn untapped_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_you_control::<{ card_types(&[CardType::Creature]) }>(q, asker, id)
}

/// "An untapped legendary creature you control" as the permanent a cost taps (CR 118.3, 205.4a): legendary is a supertype, read
/// as the layers made it. One that came under its controller's control this turn counts: the cost is not that creature's {T}
/// (CR 302.6). Relic of Legends and Dungeon Descent print it.
pub fn untapped_legendary_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_creature_you_control(q, asker, id) && q.chars(id).supertypes.legendary
}

/// "An untapped white creature you control" as the permanents a cost taps (CR 118.3, 105.2): white as the layers made it, the word
/// read through the text of the card whose cost it is (CR 612.2). One that came under its controller's control this turn counts:
/// the cost is not that creature's {T} (CR 302.6). Battle Screech's flashback taps three, Prismatic Strands's one.
pub fn untapped_white_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_creature_you_control(q, asker, id) && q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

/// "An untapped artifact you control" as the permanents a cost taps (CR 118.3): Urza, Lord High Artificer's mana ability taps
/// one, Tenured Tethermage's two, Secluded Starforge's X (`tap_x_untapped`). An artifact creature that came under your control
/// this turn counts (CR 302.6 limits only {T}).
pub fn untapped_artifact_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_you_control::<{ card_types(&[CardType::Artifact]) }>(q, asker, id)
}

/// The card types a `untapped_you_control` filter reads, as a bitset: `card_types(&[CardType::Artifact, CardType::Creature])`.
pub const fn card_types(types: &[CardType]) -> u16 {
    TypeSet::of(types).0
}

/// "Tap [N] untapped artifacts, creatures, and/or lands you control" as the permanents a cost taps (CR 602.2b, 118.3): any untapped
/// permanent of the asker's controller with at least one of the card types `TYPES` (`card_types`), the source itself and one that came
/// under their control this turn included (CR 302.6 limits only a creature's own {T} ability, and this taps permanents as a cost). A
/// permanent with several of the types is one choice, tapped once. Worf, Honor-Bound Warrior, Adaptive Gemguard and Warden of the Inner
/// Sky (artifacts and/or creatures), Fear of Exposure (creatures and/or lands) and Guardian of the Great Door
/// (artifacts, creatures and/or lands) print it.
pub fn untapped_you_control<const TYPES: u16>(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller && !q.obj(id).tapped && q.chars(id).types.0 & TYPES != 0
}

/// "if you control no untapped lands" as an intervening condition (CR 603.4): asked as the trigger is checked and again as it resolves.
/// Well of Life, Well of Discovery and Keldon Berserker print it.
pub fn you_control_no_untapped_lands(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| untapped_you_control::<{ card_types(&[CardType::Land]) }>(q, asker, id))
}

/// "At the beginning of each player's upkeep, if that player has no cards in hand" as an intervening condition (CR 603.4): asked as the
/// upkeep begins and again as the trigger resolves, of the active player, whose upkeep it is. Asylum Visitor and Ghirapur Orrery print it.
pub fn active_player_has_no_cards_in_hand(q: &dyn Query, _: &Asker) -> bool {
    let state = q.state();
    state.zone(Zone::hand(state.turn.active)).is_empty()
}

/// "Tap three untapped [creature type]s you control" as the permanents a cost taps (CR 602.2b, 118.3): any untapped permanent of its
/// controller's with the creature type `SUBTYPE` (`lands::sub`) as the layers made it, a changeling included, the source itself among them
/// if it has the type, and one that came under their control this turn too (CR 302.6 limits only a creature's own {T} ability). The type
/// is read through the words of the text of the object that asks (CR 612.2). High Perfect Morcant and Lathril, Blade of the Elves (Elves),
/// Q, Your Illustrious Host (Faeries), Villainous Syndication (Villains) and Boiling Rock Rioter (an Ally) print it.
pub fn untapped_subtype_you_control<const SUBTYPE: u16>(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.controller(id) == asker.controller && !q.obj(id).tapped && q.chars(id).has_subtype(lands::word(q, asker.source, SUBTYPE))
}

/// Delirium (an ability word, CR 207.2c): four or more card types among the cards in `player`'s graveyard. Fear of Missing Out and
/// Unholy Heat read it; a static ability asks the same of a `LayerQuery` with `statics::itself_with_delirium`.
pub fn delirium(q: &dyn Query, player: PlayerId) -> bool {
    card_types_in_graveyard(q, player) >= 4
}

/// Spell mastery (an ability word, CR 207.2c): two or more instant and/or sorcery cards in `player`'s graveyard. Fiery Impulse reads
/// it as it resolves; Ghitu Lavarunner's static ability asks the same of a `LayerQuery` with `statics::spell_mastery`.
pub fn spell_mastery(q: &dyn Query, player: PlayerId) -> bool {
    q.graveyard_of(player).iter().filter(|&&c| q.chars(c).is(CardType::Instant) || q.chars(c).is(CardType::Sorcery)).count() >= 2
}

/// How many creature cards are in `player`'s graveyard (CR 404.1, 109.5): cards only, never tokens, counted as it is asked.
/// Grist, the Hunger Tide, Kraul Harpooner and Golgari Grave Troll count them for a number; Arnim Zola, Bio-Fanatic, HYDRA
/// Troopers and Klaw, Sonic Subjugator ask it against a limit.
pub fn creature_cards_in_graveyard(q: &dyn Query, player: PlayerId) -> usize {
    q.graveyard_of(player).iter().filter(|&&card| q.chars(card).is(CardType::Creature)).count()
}

/// "If a creature card in your graveyard has flying. ... first strike, double strike, deathtouch, hexproof, indestructible, lifelink,
/// menace, reach, trample, and vigilance" (CR 404.1, 702): which of those keywords the creature cards in `player`'s graveyard have, in
/// that printed order, each once, and every quality of their "hexproof from [quality]", which is a hexproof ability (CR 702.11e).
/// Trample over planeswalkers is a variant of trample (CR 702.19c) and comes as itself (the ruling on Bleeding Effect).
/// Bleeding Effect gives them to creatures and Kathril, Aspect Warper puts counters of them.
pub fn keywords_of_creature_cards_in_graveyard(q: &dyn Query, player: PlayerId) -> (Vec<Keyword>, HexproofFrom) {
    const NAMED: [Keyword; 12] = [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::DoubleStrike,
        Keyword::Deathtouch,
        Keyword::Hexproof,
        Keyword::Indestructible,
        Keyword::Lifelink,
        Keyword::Menace,
        Keyword::Reach,
        Keyword::Trample,
        Keyword::TrampleOverPlaneswalkers,
        Keyword::Vigilance,
    ];
    let cards: Vec<Chars> = q.graveyard_of(player).iter().map(|&card| q.chars(card)).filter(|c| c.is(CardType::Creature)).collect();
    let present = NAMED.into_iter().filter(|&k| cards.iter().any(|c| c.has(k))).collect();
    (present, cards.iter().fold(HexproofFrom::NONE, |all, c| all.and(c.hexproof_from)))
}

/// How many land cards are in `player`'s graveyard (CR 404.1, 205.2): cards only, never tokens, counted as it is asked. Cavalier of
/// Flame and Ruination Rioter deal that much damage.
pub fn land_cards_in_graveyard(q: &dyn Query, player: PlayerId) -> usize {
    q.graveyard_of(player).iter().filter(|&&card| q.chars(card).is(CardType::Land)).count()
}

/// How many noncreature, nonland cards are in `player`'s graveyard (CR 404.1, 205.2): cards only, never tokens, counted as it is
/// asked, the types a card has there, so an artifact creature or a land creature does not count and a Kindred noncreature card does.
/// Serpent of the Pass and Ravenous Cosmozoan reduce their cost by it and Summon: Esper Ramuh deals that much damage.
pub fn noncreature_nonland_cards_in_graveyard(q: &dyn Query, player: PlayerId) -> usize {
    q.graveyard_of(player).iter().filter(|&&card| !q.chars(card).is(CardType::Creature) && !q.chars(card).is(CardType::Land)).count()
}

/// How many cards in `player`'s graveyard are instant cards, sorcery cards, and/or have an Adventure (CR 716.1, 404.1): each counted
/// once however many of those it is, as it is asked. A card that has an Adventure counts whether or not it was ever cast as one, and
/// a card the graveyard holds counts as the card it is there, so a creature card with an Adventure is not an instant or a sorcery but
/// has one (the Hearth Elemental ruling). Hearth Elemental reduces its cost by it and Frantic Firebolt adds it to its damage.
pub fn instant_sorcery_or_adventure_cards_in_graveyard(q: &dyn Query, player: PlayerId) -> usize {
    q.graveyard_of(player)
        .iter()
        .filter(|&&id| library::instant_or_sorcery_card(q, id) || library::card_has_an_adventure(q, id))
        .count()
}

/// How many cards of `subtype` are in `player`'s graveyard (CR 205.3d, 404.1): cards only, never tokens, and any card type, a
/// Kindred noncreature card included, counted as it is asked. Morcant's Eyes, Dawnhand Eulogist, Creakwood Safewright and Gloom
/// Ripper count the Elf cards for a number; Lys Alana Dignitary and Trystan, Callous Cultivator ask whether there is one.
pub fn subtype_cards_in_graveyard(q: &dyn Query, player: PlayerId, subtype: Subtype) -> usize {
    q.graveyard_of(player).iter().filter(|&&card| q.chars(card).has_subtype(subtype)).count()
}

/// How many card types are among the cards in `player`'s graveyard (CR 205.2a, 702.138a): each type counted once however many
/// cards have it, a card with several types giving each of them. Delirium reads it against four; Omnivorous Flytrap's "six or
/// more card types among cards in your graveyard" reads it again against six as its ability resolves.
pub fn card_types_in_graveyard(q: &dyn Query, player: PlayerId) -> usize {
    let mut types = TypeSet::NONE;
    for id in q.graveyard_of(player) {
        for t in q.chars(id).types.iter() {
            types = types.with(t);
        }
    }
    types.iter().count()
}

/// How many card types the cards have among them (CR 205.2a), each counted once however many cards have it. Escape counts the
/// cards it exiles against its number; Polluted Cistern counts the batch of cards put into its controller's graveyard.
pub fn card_types_among(q: &dyn Query, cards: &[ObjectId]) -> usize {
    CardType::ALL.iter().filter(|&&kind| cards.iter().any(|&c| q.chars(c).is(kind))).count()
}

/// "As an additional cost to cast this spell, pay {4} or sacrifice an artifact or creature" (CR 601.2b, 118.8): the two ways
/// of paying it, for a card's `additional_choice`. Deadly Precision and Stir Up Trouble print it.
pub static PAY_FOUR_OR_SACRIFICE_AN_ARTIFACT_OR_CREATURE: [ExtraCost; 2] = [
    ExtraCost { text: "Pay {4}", cost: Cost { mana: mana("{4}"), ..Cost::NONE } },
    ExtraCost { text: "Sacrifice an artifact or creature", cost: Cost::sacrifice(1, targets::filters::artifact_or_creature) },
];

/// Threshold (ability word, CR 207.2c): seven or more cards in `player`'s graveyard, counted as the question is asked.
/// Cabal Ritual's "threshold" (the resolving spell is on the stack, so not counted), Eye of Jace and Tersa Lightshatter read it.
pub fn threshold(q: &dyn Query, player: PlayerId) -> bool {
    q.graveyard_of(player).len() >= 7
}

/// "If there are seven or more cards in your graveyard" / "activate only if ..." as a condition on an ability (CR 603.4, 602.5b):
/// asked of the ability's controller as it triggers or is offered, and again as a trigger resolves. De-Evolve, Loot the Anomaly,
/// Tersa Lightshatter and Kiora, the Rising Tide print it.
pub fn you_have_threshold(q: &dyn Query, asker: &Asker) -> bool {
    threshold(q, asker.controller)
}

/// "Tap an untapped creature you control" as a cost (CR 118.3): one creature its payer chooses, summoning sick or not,
/// since it is not the {T} symbol of that creature (CR 107.5, 302.6). Earthcraft, Kyren Negotiations and Springleaf Drum
/// print it.
pub const TAP_AN_UNTAPPED_CREATURE: Cost = Cost::tap_untapped(1, untapped_creature_you_control);

/// "Tap another untapped creature you control" as a cost (CR 118.3): as `TAP_AN_UNTAPPED_CREATURE`, but never the ability's
/// own source, even when it is a creature ("another"). Station (CR 702.184a) and Tyvar, the Pummeler print it.
pub const TAP_ANOTHER_UNTAPPED_CREATURE: Cost = Cost::tap_untapped(1, another_untapped_creature_you_control);

/// "Another untapped creature you control" (CR 118.3): an untapped creature under the asker's control other than the ability's
/// own source, the filter of `TAP_ANOTHER_UNTAPPED_CREATURE` and of a cost that taps several (`Cost::tap_untapped(3, ..)`; Voyager
/// Glidecar).
pub fn another_untapped_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && untapped_creature_you_control(q, asker, id)
}

/// "Target instant or sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its
/// mana cost" (CR 702.34a): its controller may cast it from the graveyard this turn for its mana cost, and it is exiled
/// instead of going anywhere else as it leaves the stack. Snapcaster Mage and Flashback print it.
pub fn grant_flashback(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.target_legal(item, 0)
        && let Target::Object(card) = item.target(0)
    {
        g.allow_play(card, item.controller, PlayGrant { expiry: Expiry::EndOfTurn, flashback: true, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "Each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana
/// cost" (CR 702.34a): `grant_flashback` for every such card in its controller's graveyard as this resolves. It changes what those
/// cards have, so the set is fixed now: a card put there later this turn does not gain it (CR 611.2c). Backdraft Hellkite,
/// Past in Flames and Will of the Jeskai print it.
pub fn grant_flashback_to_each_instant_and_sorcery_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = g
        .state()
        .graveyard_cards(you)
        .filter(|&card| {
            let chars = g.chars(card);
            chars.is(CardType::Instant) || chars.is(CardType::Sorcery)
        })
        .collect();
    instruction(g, |g| {
        for &card in &cards {
            g.allow_play(card, you, PlayGrant { expiry: Expiry::EndOfTurn, flashback: true, ..PlayGrant::CAST });
        }
    });
    Ok(())
}

/// Connive (CR 701.50): draw a card, then discard a card; if a nonland card was discarded, put a +1/+1 counter on
/// the creature. A creature that has left the battlefield still connives, and takes no counter; its controller is
/// the one it had last (CR 608.2h).
pub fn connive(g: &mut dyn Game, creature: ObjectId, source: ObjectId) -> Result<(), Suspend> {
    connive_n(g, creature, source, 1)
}

/// Connive N (CR 701.50): draw N cards, then discard N (as many as the hand holds), together, and a +1/+1 counter
/// goes on the creature for each nonland card discarded, read where it went by its discard (`hand::discarded_nonland_card`:
/// one put into a hidden zone unrevealed is undefined, no nonland card, CR 701.9c). `Event::Connived` is recorded once all of
/// that is done, even if some or all of it was impossible (CR 701.50f), naming the controller the creature had.
/// Raffine, Scheming Seer connives X; Ledger Shredder, 1.
pub fn connive_n(g: &mut dyn Game, creature: ObjectId, source: ObjectId, count: u32) -> Result<(), Suspend> {
    // A permanent that would connive 0 does not connive (CR 701.50e): no event, so nothing replaces it.
    if count == 0 {
        return Ok(());
    }
    g.would_connive(creature, count);
    let player = g.obj(creature).controller;
    g.draw(player, count);
    let chosen = choose_from_hand(g, player, source, count)?;
    let discarded = g.discard_together(&chosen);
    let nonland = discarded.iter().filter(|&&c| hand::discarded_nonland_card(&*g, c)).count() as i32;
    if nonland > 0 && g.is_on_battlefield(creature) && g.obj(creature).became.is_none() {
        g.add_counters(creature, CounterKind::PlusOne, nonland);
    }
    g.connived(creature, player);
    Ok(())
}

/// Several permanents instructed to connive at the same time (CR 701.50c): the first player in APNAP order who controls one
/// or more of those still to connive - or last controlled, for one no longer on the battlefield (CR 701.50b) - chooses one
/// of them and it connives (`connive`), then again for the rest, one at a time, until every one has. A player who controls
/// only one is not asked. One that has left the battlefield is offered too, as it last existed: it still connives. Lethal
/// Scheme ("each creature that convoked this spell connives") and Change of Plans ("each of X target creatures you control
/// connive") print it.
pub fn connive_each(g: &mut dyn Game, permanents: &[ObjectId], source: ObjectId) -> Result<(), Suspend> {
    const NEXT: select::Selection = select::Selection::new(select::Count::Exactly(1)).called("creature to connive next");
    each_in_turn(g, permanents, source, NEXT, |g, next| connive(g, next, source))
}

/// Several permanents instructed to do the same thing at the same time, one after another in their controllers' order: explore
/// (CR 701.44d) and connive (CR 701.50c). The first player in APNAP order who controls one or more of those left - or last
/// controlled, for one no longer on the battlefield - chooses `next` among theirs and it does `act`, then again for the rest until
/// every one has. A player who controls only one is not asked. `connive_each` and Hakbal of the Surging Soul ("each Merfolk
/// creature you control explores") use it.
pub fn each_in_turn(
    g: &mut dyn Game,
    permanents: &[ObjectId],
    source: ObjectId,
    next: select::Selection,
    act: impl Fn(&mut dyn Game, ObjectId) -> Result<(), Suspend>,
) -> Result<(), Suspend> {
    let mut left = permanents.to_vec();
    while let Some(player) = g.state().apnap().find(|&p| left.iter().any(|&c| g.obj(c).controller == p)) {
        let theirs: Vec<ObjectId> = left.iter().copied().filter(|&c| g.obj(c).controller == player).collect();
        let one = if let [only] = theirs[..] {
            only
        } else {
            let Some(&chosen) = choose::select(g, player, source, Purpose::Choose, theirs, next.clone())?.first() else { return Ok(()) };
            chosen
        };
        left.retain(|&c| c != one);
        act(g, one)?;
    }
    Ok(())
}

/// "Exile target [permanent], then return it to the battlefield tapped under its owner's control" (CR 608.2c, 110.5b): the first
/// target, if it is still legal, leaves and comes back as a new object (CR 400.7), as `exile_and_return` does it but tapped. A merged
/// permanent is exiled as each of its cards, and each returns (CR 731.3c). The Mighty Thor, Jane Foster and Eldrazi Confluence
/// print it.
pub fn exile_first_target_then_return_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    exile_and_return_tapped(g, &[permanent])
}

/// "Exile [these permanents], then return them to the battlefield tapped under their owner's control": `exile_and_return`, each
/// card entering tapped (CR 110.5b). Gandalf, Shadow's Foe prints it of up to three lands, and
/// `exile_first_target_then_return_tapped` is it of one target.
pub fn exile_and_return_tapped(g: &mut dyn Game, permanents: &[ObjectId]) -> Result<(), Suspend> {
    let returning: Vec<(ObjectId, PlayerId, bool)> = g
        .exile_all(permanents)
        .into_iter()
        .filter(|&card| !g.obj(card).token && g.obj(card).zone.is(ZoneKind::Exile))
        .map(|card| (card, g.obj(card).owner, true))
        .collect();
    g.put_all_onto_battlefield_as(&returning)?;
    Ok(())
}

/// "Exile [it], then return it to the battlefield transformed under [a player's] control" (CR 712.11a): Ajani,
/// Nacatl Pariah, Fable of the Mirror-Breaker and The Legend of Roku print it. Nothing if the permanent has left the
/// battlefield already, since the new object is not the one the ability means (CR 400.7).
pub fn exile_and_return_transformed(g: &mut dyn Game, permanent: ObjectId, under: PlayerId) -> Result<(), Suspend> {
    if g.obj(permanent).became.is_some() || !g.is_on_battlefield(permanent) {
        return Ok(());
    }
    // A token that is exiled is gone for good (CR 111.7): only a card comes back - each card a merged permanent became (CR
    // 731.3c), of which only a double-faced one returns transformed (CR 712.11a).
    for exiled in g.exile_all(&[permanent]) {
        if !g.obj(exiled).token && g.obj(exiled).zone.is(ZoneKind::Exile) {
            g.put_onto_battlefield_transformed(exiled, under, false)?;
        }
    }
    Ok(())
}

/// "Exile this Saga, then return it to the battlefield transformed under your control" as an ability's whole effect (CR 712.11a,
/// 110.2a): `exile_and_return_transformed` under the ability's controller, who need not own the card. Fable of the
/// Mirror-Breaker, The Legend of Kuruk, Azusa's Many Journeys and The Modern Age print it.
pub fn exile_this_then_return_it_transformed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_and_return_transformed(g, item.object, item.controller)
}

/// "Exile [this permanent], then return it to the battlefield transformed under its owner's control" as an ability's whole effect
/// (CR 712.11a, 110.2a): whoever controlled it. Huatli, Poet of Unity, Crystal Fragments, Jecht, Reluctant Guardian and
/// Jin-Gitaxias print it.
pub fn exile_this_then_return_it_transformed_under_its_owners_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let owner = g.obj(item.object).owner;
    exile_and_return_transformed(g, item.object, owner)
}

/// "Exile [these permanents], then return them to the battlefield under their owner's control": all exiled at once (CR 608.2c,
/// 101.4), then all returned at once, as new objects (CR 400.7). A token exiled this way ceases to exist and does not return
/// (CR 111.7). Ephemerate, Displacer Kitten, Skycoach Conductor, The Mind Stone and Gone Fishing print it.
pub fn exile_and_return(g: &mut dyn Game, permanents: &[ObjectId]) -> Result<(), Suspend> {
    exile_and_return_objects(g, permanents).map(|_| ())
}

/// `exile_and_return`, the new objects that came back, for a card that then does something to them: Essence Flux's "If it's
/// a Spirit, put a +1/+1 counter on it."
pub fn exile_and_return_objects(g: &mut dyn Game, permanents: &[ObjectId]) -> Result<Vec<ObjectId>, Suspend> {
    let returning: Vec<(ObjectId, PlayerId)> = g
        .exile_all(permanents)
        .into_iter()
        .filter(|&card| !g.obj(card).token && g.obj(card).zone.is(ZoneKind::Exile))
        .map(|card| (card, g.obj(card).owner))
        .collect();
    g.put_all_onto_battlefield(&returning)
}

/// "Exile target creature you control, then return it to the battlefield under its owner's control" (CR 701.13, 400.7), the target in
/// slot 0: `exile_and_return` as an ability's whole effect. Nothing if it is no longer a legal target (CR 608.2b), and a token does
/// not return (CR 111.7). Airbender Ascension, Distinguished Conjurer, Go Ninja Go and Pegasus Guardian print it.
pub fn exile_and_return_target_0(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    exile_and_return(g, &[creature])
}

/// "Exile target creature you control, then return it to the battlefield under its owner's control. Draw a card":
/// `exile_and_return_target_0`, then the card (CR 608.2c), which is drawn whether or not anything returned: a token does not (CR
/// 111.7). Blur and Acrobatic Maneuver print it.
pub fn exile_and_return_target_0_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_and_return_target_0(g, item)?;
    effects::draw(g, item, 1)
}

/// "Exile up to two target creatures you control, then return those cards to the battlefield under their owner's control":
/// `exile_and_return` of every target still legal as the spell resolves (CR 608.2b). Displace and Illusionist's Stratagem print it.
pub fn exile_and_return_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = targets::legal_objects(g, item);
    exile_and_return(g, &permanents)
}

/// "Exile [this permanent], then return it to the battlefield under your control" (CR 701.13, 400.7, 110.2a): `exile_and_return`,
/// the new object entering under `player`, whoever owns it. Nothing if the permanent has left the battlefield already (CR 400.7),
/// and a token does not return (CR 111.7). Deadeye Navigator prints it of itself, and `exile_and_return_target_0_under_your_control` is it of a target.
pub fn exile_and_return_under(g: &mut dyn Game, permanent: ObjectId, player: PlayerId) -> Result<(), Suspend> {
    let returning: Vec<(ObjectId, PlayerId)> = g
        .exile_all(&[permanent])
        .into_iter()
        .filter(|&card| !g.obj(card).token && g.obj(card).zone.is(ZoneKind::Exile))
        .map(|card| (card, player))
        .collect();
    g.put_all_onto_battlefield(&returning)?;
    Ok(())
}

/// "Exile target [permanent], then return it to the battlefield under your control" (CR 701.13, 400.7, 110.2a), as the whole
/// effect of a spell or ability: `exile_and_return_under` its controller for the first target, whoever owns it. Nothing if no
/// target was chosen or it is no longer legal (CR 608.2b). Cloudshift, Ruin Ghost and Thassa, Deep-Dwelling print it.
pub fn exile_and_return_target_0_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    exile_and_return_under(g, permanent, item.controller)
}

/// "Exile this Saga, then return it to the battlefield (front face up)" as an ability's whole effect (CR 701.13, 400.7, 110.2a):
/// `exile_and_return_under` the ability's controller, since the text names no owner: whoever controls the Saga by then, or owns
/// it, makes no difference. Jin-Gitaxias, Sheoldred, Urabrask and Vorinclex print it on their Sagas' last chapters, and so do Terra,
/// Magical Adept, Jill, Shiva's Dominant, Dion, Bahamut's Dominant, Clive, Ifrit's Dominant and Joshua, Phoenix's Dominant.
pub fn exile_this_then_return_it_front_face_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_and_return_under(g, item.object, item.controller)
}

/// Exiles the targeted card, if it is still a legal target.
pub fn exile_target(g: &mut dyn Game, item: &StackItem, slot: usize) -> bool {
    if !g.target_legal(item, slot) {
        return false;
    }
    if let Target::Object(id) = g.state().target(item, slot) {
        g.exile(id);
        return true;
    }
    false
}

/// Destroys the targeted permanent, if it is still a legal target (CR 701.8, 608.2b); the permanent, so a caller can go on
/// to read what it was (its controller, its power). Disenchant and Vindicate print it.
pub fn destroy_target(g: &mut dyn Game, item: &StackItem, slot: usize) -> Option<ObjectId> {
    let id = targets::object(g, item, slot)?;
    g.destroy(id);
    Some(id)
}

/// "Destroy target [thing]. It can't be regenerated" (CR 701.8, 701.19c): `destroy_target` that a regeneration shield does
/// not save. Snuff Out and Echoing Ruin print it.
pub fn destroy_target_no_regen(g: &mut dyn Game, item: &StackItem, slot: usize) -> Option<ObjectId> {
    let id = targets::object(g, item, slot)?;
    g.destroy_no_regen(id);
    Some(id)
}

/// Counters the targeted spell, if it is still a legal target (CR 701.6, 608.2b): Counterspell and Annul print it.
pub fn counter_target(g: &mut dyn Game, item: &StackItem, slot: usize) -> Option<ObjectId> {
    let spell = targets::object(g, item, slot)?;
    g.counter(spell);
    Some(spell)
}

/// Counters the targeted activated or triggered ability (CR 701.6, 115.1), if it is still a legal target (CR 608.2b): the
/// ability as it was on the stack, so a caller can go on to read whose it was and what its source is. Stifle, Tishana's
/// Tidebinder and Ertai Resurrected print it.
pub fn counter_target_ability(g: &mut dyn Game, item: &StackItem, slot: usize) -> Option<StackItem> {
    if slot >= item.target_count as usize || !g.target_legal(item, slot) {
        return None;
    }
    let Target::Ability(serial) = g.state().target(item, slot) else { return None };
    let at = g.state().stack.iter().position(|i| i.serial == serial)?;
    let countered = g.state().stack[at];
    g.counter_item(countered.object, at);
    Some(countered)
}

/// "Counter target spell, activated ability, or triggered ability": counters whichever the target in `slot` is, a spell
/// (`counter_target`) or an ability (`counter_target_ability`), if it is still a legal target (CR 701.6, 608.2b). Returns
/// the controller it had on the stack, read before it was countered, for "its controller draws a card". Disallow,
/// Louisoix's Sacrifice, Consign to Memory and Ertai Resurrected's first mode print it.
pub fn counter_target_spell_or_ability(g: &mut dyn Game, item: &StackItem, slot: usize) -> Option<PlayerId> {
    match item.target(slot) {
        Target::Ability(_) => counter_target_ability(g, item, slot).map(|ability| ability.controller),
        _ => {
            let spell = targets::object(g, item, slot)?;
            let controller = g.controller(spell);
            g.counter(spell);
            Some(controller)
        }
    }
}

/// What "counter [it] unless [its controller] pays [cost]" asks the payer (CR 118.12a): ward's (CR 702.21a) and the
/// counterspells' that leave it to the spell's controller (Mana Leak, No More Lies), worded for what declining does as it is
/// asked - countered, can't be countered, or nothing left to counter - at every ask (`countered_unless_paid`, a `Wording`).
/// `Declined` is that judgment, for a question in other words (ward's other costs, Mana Vortex's sacrifice).
pub use cantrip_api::intrinsic::{counter_unless_question, counter_unless_wording, countered_unless_paid, Declined, COUNTERED_UNLESS_PAID};

/// "Counter target spell unless its controller pays `cost`" (CR 118.12, 701.6): the spell's controller is asked, and may
/// make mana for it while asked; the cost is judged as the effect resolves, so a card whose cost depends on the board
/// (Override's {1} per artifact) reads it first and passes it. Mana Leak and Miscalculation print it with a fixed cost.
pub fn counter_unless_pays(g: &mut dyn Game, item: &StackItem, slot: usize, cost: ManaCost) -> Result<Option<ObjectId>, Suspend> {
    Ok(counter_unless_pays_reporting(g, item, slot, cost)?.map(|(spell, _)| spell))
}

/// `counter_unless_pays` that also says whether the spell's controller paid, for "Counter target spell unless its controller pays {2}.
/// If they do, you create a Lander token" (CR 118.12, 608.2c): the spell and `true` if they paid, `false` if they did not (the
/// spell is countered), `None` if the target was no longer legal. Divert Disaster prints it, and Power Sink ("If they don't,
/// they tap all lands with mana abilities they control") reads the other answer.
pub fn counter_unless_pays_reporting(g: &mut dyn Game, item: &StackItem, slot: usize, cost: ManaCost) -> Result<Option<(ObjectId, bool)>, Suspend> {
    let Some(spell) = targets::object(g, item, slot) else { return Ok(None) };
    let payer = g.controller(spell);
    let paid = g.may_pay_worded(g.item_asker(item, payer), spell, Cost { mana: cost, ..Cost::NONE }, countered_unless_paid(Target::Object(spell)))?;
    if !paid {
        g.counter(spell);
    }
    Ok(Some((spell, paid)))
}

/// "Counter target spell unless its controller pays {X}" where the text defines X (CR 107.3c, 118.12a): the X this spell
/// was cast with (Spectral Denial; Condescend), or a number it names ("where X is this creature's power": Mausoleum
/// Wanderer). The payment is the {X} at that X (`ManaCost::defined_x`), a cost that contains {X} - never that much generic mana - asked
/// even when X is 0 (CR 118.5). As `counter_unless_pays_reporting`: the spell and whether its controller paid, `None` if
/// the target was no longer legal.
pub fn counter_unless_pays_x(g: &mut dyn Game, item: &StackItem, slot: usize, x: u32) -> Result<Option<(ObjectId, bool)>, Suspend> {
    let Some(spell) = targets::object(g, item, slot) else { return Ok(None) };
    let payer = g.controller(spell);
    let paid = g.may_pay_worded(g.item_asker(item, payer), spell, of_mana(ManaCost::defined_x(x)), countered_unless_paid(Target::Object(spell)))?;
    if !paid {
        g.counter(spell);
    }
    Ok(Some((spell, paid)))
}

/// "Counter target spell unless its controller pays {1} for each card in your graveyard" (CR 118.12a): the cards are counted as the
/// spell resolves, while it is still on the stack and not yet in the graveyard (CR 608.2n), so it is not counted. The cost is that
/// much generic mana, no {X}, and is asked even when it is {0} (CR 118.5). Nothing happens if the target is no longer legal
/// (CR 608.2b). Circular Logic and Countervailing Winds print it.
pub fn counter_unless_pays_per_card_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.state().graveyard_cards(item.controller).count() as u32;
    counter_unless_pays(g, item, 0, generic(cards))?;
    Ok(())
}

/// What "counter target spell unless its controller pays [cost]. If that spell is countered this way, exile it instead"
/// asks the payer (CR 118.12a) of a spell that can be countered: the refusal says where the spell goes. Asked through
/// `counter_unless_wording`, which words it otherwise for a spell that can't be countered or has left the stack.
pub const COUNTERED_AND_EXILED_UNLESS_PAID: Question =
    Question::new("Countered", "pay {cost}, or {subject} is countered and exiled?", "", "Pay {cost}", "Let it be countered");

/// "Counter target spell unless its controller pays `cost`. If that spell is countered this way, exile it instead of putting
/// it into its owner's graveyard" (CR 118.12, 701.6, 614.1a): `counter_unless_pays`, with the countered spell exiled. No More
/// Lies ({3}) prints it (Spell Shrivel and Reject too); Syncopate's {X} is paid as an {X} in its own file.
pub fn counter_unless_pays_else_exile(g: &mut dyn Game, item: &StackItem, slot: usize, cost: ManaCost) -> Result<(), Suspend> {
    let Some(spell) = targets::object(g, item, slot) else { return Ok(()) };
    let payer = g.controller(spell);
    let wording = counter_unless_wording(Target::Object(spell), &COUNTERED_AND_EXILED_UNLESS_PAID);
    if !g.may_pay_worded(g.item_asker(item, payer), spell, Cost { mana: cost, ..Cost::NONE }, wording)? {
        g.counter_to(spell, CounterTo::Exile);
    }
    Ok(())
}

/// "Counter [`spell`]. If that spell is countered this way, exile it instead of putting it into its owner's graveyard" (CR 701.6a,
/// 614.1a), for what the text goes on to say of the exiled card: the card in exile (CR 400.7), or none if the spell could not be
/// countered or something put it elsewhere. Kheru Spellsnatcher, Thranduil's Decree and Transcendent Dragon print it.
pub fn counter_into_exile(g: &mut dyn Game, spell: ObjectId) -> Option<ObjectId> {
    g.counter_to(spell, CounterTo::Exile);
    g.found_after_move(spell).filter(|&card| g.obj(card).zone.is(ZoneKind::Exile))
}

/// Exiles the targeted permanent until `source` leaves the battlefield (CR 610.3, 400.7): a returning card is a new
/// object. The permanent that was exiled, if the target was still legal. Aang's Iceberg and Conclave Tribunal print it
/// (Portable Hole and Sheltered by Ghosts as well).
pub fn exile_target_until_leaves(g: &mut dyn Game, item: &StackItem, slot: usize) -> Option<ObjectId> {
    let id = targets::object(g, item, slot)?;
    g.exile_with(&[id], g.linked(item), true);
    Some(id)
}

/// "Exile each/all <permanents> ... until this leaves the battlefield" (CR 610.3, 400.7): every battlefield permanent
/// `keep` accepts, whoever controls it, chosen as the ability resolves and exiled together as one operation (CR 101.4).
/// Nothing is exiled at all if the source already left (CR 610.3b). Pinnacle Starcage and Temporary Lockdown print it.
pub fn exile_all_until_leaves(g: &mut dyn Game, item: &StackItem, mut keep: impl FnMut(&mut dyn Game, ObjectId) -> bool) {
    let on_battlefield: Vec<ObjectId> = g.state().battlefield().iter().copied().collect();
    let chosen: Vec<ObjectId> = on_battlefield.into_iter().filter(|&id| keep(&mut *g, id)).collect();
    g.exile_with(&chosen, g.linked(item), true);
}

/// The resolution of "exile target ... until this leaves the battlefield" as a triggered ability's effect: exiles the
/// slot 0 target (`exile_target_until_leaves`). It is not exiled at all if the source already left (CR 610.3b).
/// Portable Hole and Seam Rip use it.
pub fn exile_target_until_leaves_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target_until_leaves(g, item, 0);
    Ok(())
}

/// "Exile that creature until this creature leaves the battlefield" (CR 610.3): the creature the trigger is about, its subject, if it
/// is still the object it was (CR 400.7). It is not exiled at all if the source already left (CR 610.3b). Grasping Giant prints it of a
/// creature that blocked it, Hixus, Prison Warden of one that dealt combat damage to you.
pub fn exile_subject_until_leaves(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.exile_with(&[creature], g.linked(item), true);
    }
    Ok(())
}

const EXILE_UNTIL_LEAVES: Question = Question::new(
    "ExileUntilLeaves",
    "exile the target until {source} leaves the battlefield?",
    "It returns to the battlefield then",
    "Exile it",
    "Don't",
);

/// "You may exile target ... until this leaves the battlefield" as a triggered ability's effect (CR 603.1, 610.3): the target is
/// chosen as the ability goes on the stack, and whether to exile it as it resolves; a no exiles nothing. It is not exiled at all
/// if the source already left (CR 610.3b). Angel of Sanctions and Suspension Field print it.
pub fn may_exile_target_until_leaves_effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may(g, item.controller, item.object, Purpose::Ask(&EXILE_UNTIL_LEAVES))? {
        exile_target_until_leaves(g, item, 0);
    }
    Ok(())
}

/// "Exile <target> until this enchantment leaves the battlefield. You gain 2 life." (CR 610.3), whatever the slot 0 target
/// is: the life is gained whether or not a target was chosen (an "up to one" slot). A target that was chosen and is illegal as
/// the ability resolves makes the whole ability not resolve, the life included (CR 608.2b, the rulings): the core never runs
/// this. Liminal Hold, Prayer of Binding and Makeshift Binding print it.
pub fn exile_target_until_leaves_and_you_gain_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_target_until_leaves(g, item, 0);
    effects::gain_life(g, item, 2)
}

/// "When this enchantment enters, exile up to one target nonland permanent an opponent controls until this enchantment leaves
/// the battlefield. You gain 2 life." (`exile_target_until_leaves_and_you_gain_2_life`). Liminal Hold and Prayer of Binding
/// print it.
pub const ENTERS_EXILE_UP_TO_ONE_NONLAND_PERMANENT_AN_OPPONENT_CONTROLS_UNTIL_LEAVES_AND_YOU_GAIN_2_LIFE: AbilityDef = triggered(
    triggers::THIS_ENTERS,
    exile_target_until_leaves_and_you_gain_2_life,
    "When this enchantment enters, exile up to one target nonland permanent an opponent controls until this enchantment leaves the battlefield. You gain 2 life.",
)
.targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS.between(0, 1)]);

/// Airbend (CR 701.65a): exiles the resolving ability's legal targets together (`airbend_all`). Appa, Steadfast Guardian
/// and Aang, Swift Savior print it.
pub fn airbend(g: &mut dyn Game, item: &StackItem) {
    let targets: Vec<ObjectId> =
        (0..item.target_count as usize).filter(|&slot| g.target_legal(item, slot)).filter_map(|slot| g.state().target(item, slot).object()).collect();
    airbend_all(g, item.controller, &targets);
}

/// The resolution of "airbend [target(s)]" as an ability's or spell's effect (`airbend`): Aang, Swift Savior, Airbender Ascension,
/// Appa, Steadfast Guardian and Glider Staff airbend their targets so.
pub fn airbend_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    airbend(g, item);
    Ok(())
}

/// `player` airbends (CR 701.65a) these objects, targeted or not: they are exiled together, and each card exiled this way may be cast
/// by its owner for {2} rather than its mana cost for as long as it stays exiled. A token or a copy is exiled and gone: only
/// a card can be cast again. Avatar's Wrath ("airbend all other creatures") and Monk Gyatso ("you may airbend that
/// creature") airbend what they name without targeting it; `airbend` is the targeted form.
pub fn airbend_all(g: &mut dyn Game, player: PlayerId, objects: &[ObjectId]) {
    let exiled = g.exile_all(objects);
    for &object in &exiled {
        let obj = g.obj(object).clone();
        if obj.zone.is(ZoneKind::Exile) && !obj.token && !obj.card_copy {
            g.allow_play(object, obj.owner, PlayGrant { instead: Some(mana("{2}")), ..PlayGrant::CAST });
        }
    }
    // The player has airbent when they exile one or more objects as the instruction (CR 701.65b).
    if !exiled.is_empty() {
        g.bent(player, Bending::Air);
    }
}

/// "The cards in a player's hand" (CR 402.1). Beza, the Bounding Spring and Robber of the Rich compare it.
pub fn cards_in_hand(q: &dyn Query, player: PlayerId) -> usize {
    q.hand_of(player).len()
}

/// "If you have no cards in hand" (CR 402.1, 109.5), as a condition: the hand of the asking ability's controller is empty. Bloodhall
/// Priest, Case of the Crimson Pulse, Captain James T. Kirk and Gibbering Descent print it.
pub fn you_have_no_cards_in_hand(q: &dyn Query, asker: &Asker) -> bool {
    cards_in_hand(q, asker.controller) == 0
}

/// "If you have fewer than N cards in hand" (CR 402.1, 109.5), as a condition: an intervening "if" is asked as the ability triggers and again
/// as it resolves (CR 603.4). Krang, Master Mind, Kozilek, the Great Distortion, Damia, Sage of Stone, Doctor Octopus, Master Planner and
/// The Ten Rings print it.
pub fn fewer_than_cards_in_hand<const N: u32>(q: &dyn Query, asker: &Asker) -> bool {
    (cards_in_hand(q, asker.controller) as u32) < N
}

/// "Half [a player's] life, rounded up" as a cost (CR 107.1a, 119.4), read as it is to be paid: 0 for a player with 0 or less life. Garza's
/// Assassin and Temporal Extortion print it.
pub fn half_life_rounded_up(q: &dyn Query, player: PlayerId) -> Cost {
    let life = q.state().player(player).life;
    Cost::pay_life(((life + 1) / 2).max(0) as u32)
}

/// The zone a spell is cast from while its cost is worked out (CR 601.2f): the zone the card is in before it is cast,
/// or the one it was cast from once it is on the stack. Bilbo, Thief in the Night, Norman Osborn and Aven Interrupter
/// change what spells cast from certain zones cost.
pub fn zone_cast_from(q: &dyn Query, spell: ObjectId) -> Option<ZoneKind> {
    obj_zone_cast_from(q.obj(spell))
}

/// `zone_cast_from` of the spell's object itself.
fn obj_zone_cast_from(spell: &Obj) -> Option<ZoneKind> {
    if spell.zone.is(ZoneKind::Stack) { spell.cast_from } else { Some(spell.zone.kind()) }
}

/// "Cast from your graveyard" (CR 601.2f, 404.1): the spell is cast from a graveyard (`zone_cast_from`), and that graveyard is
/// `player`'s. A card in a graveyard is in its owner's, so the graveyard was `player`'s only if `player` owns the spell: one cast
/// from an opponent's graveyard (Tinybones, the Pickpocket) was not cast from yours, though you cast it. Norman Osborn's Green
/// Goblin and Doc Aurlock, Grizzled Genius ask it.
pub fn cast_from_your_graveyard(q: &dyn Query, spell: ObjectId, player: PlayerId) -> bool {
    zone_cast_from(q, spell) == Some(ZoneKind::Graveyard) && q.obj(spell).owner == player
}

/// "If this spell was cast from your hand" (CR 601.2a, 109.5, 400.3): the spell was cast from a hand (`zone_cast_from`; a copy,
/// which was not cast, was cast from no zone), and that hand is `player`'s. A card in a hand is in its owner's (CR 400.3), so it was
/// `player`'s hand only if `player` owns the spell: one cast from an opponent's hand (Sen Triplets), or one whose control has
/// changed since (Commandeer), was not cast from its controller's hand. Rebound's own check is the core's (CR 702.88a).
/// Transpose, Apex of Power and Approach of the Second Sun ask it; Baron Helmut Zemo and `triggers::you_cast_an_instant_or_sorcery_from_your_hand`
/// ask it of a spell as it is cast, Yidris, Maelstrom Wielder of the spells it gives cascade, and Twinned Vision ("wasn't cast from your hand") as it resolves.
pub fn cast_from_your_hand(q: &dyn Query, spell: ObjectId, player: PlayerId) -> bool {
    obj_cast_from_your_hand(q.obj(spell), player)
}

/// `cast_from_your_hand` of the spell's object itself, for a static ability's layer function, which reads the state
/// (`LayerQuery::state`) rather than a `Query`: Quandrix, the Proof's "instant and sorcery spells you cast from your hand".
pub fn obj_cast_from_your_hand(spell: &Obj, player: PlayerId) -> bool {
    obj_zone_cast_from(spell) == Some(ZoneKind::Hand) && spell.owner == player
}

/// "Cast from anywhere other than your hand" (CR 601.2a, 109.5, 400.3): the spell was cast - a copy was not (CR 707.10), so it
/// was cast from nowhere, and is not this - and not from `player`'s hand (`cast_from_your_hand`): from a graveyard, exile, a
/// library or the command zone, from another player's hand (Sen Triplets, Silent-Blade Oni), or from its owner's hand when
/// `player` is not that owner (a spell whose control has changed since). Spider-Verse and Kellan, the Kid
/// (`triggers::you_cast_a_spell_from_outside_your_hand`), Shadow of the Goblin, Bilbo, Thief in the Night, Otterball Antics and
/// Antiquities on the Loose ask it.
pub fn cast_from_outside_your_hand(q: &dyn Query, spell: ObjectId, player: PlayerId) -> bool {
    zone_cast_from(q, spell).is_some() && !cast_from_your_hand(q, spell, player)
}

/// "The number of creatures [player] controls": every creature on the battlefield they control, read through the layers.
/// Ajani, Nacatl Pariah, Emeritus of Truce, Oath of Druids and Stadium Headliner count it exactly so.
pub fn creatures_you_control(q: &dyn Query, player: PlayerId) -> usize {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).count()
}

/// "The number of other creatures [player] controls" (CR 109.1): every creature `player` controls except `except`, the
/// ability's own source, whether or not it is still on the battlefield. Speakeasy Server and Goldnight Redeemer print
/// "for each other creature you control".
pub fn creatures_you_control_except(q: &dyn Query, player: PlayerId, except: ObjectId) -> usize {
    q.permanents_of(player).into_iter().filter(|&id| id != except && q.chars(id).is(CardType::Creature)).count()
}

/// "The number of tapped creatures you control": every creature `player` controls that is tapped now, whatever tapped it.
/// Dragonscale General prints it (as do Harvest Season and Throne of the God-Pharaoh), and
/// `triggers::you_control_two_or_more_tapped_creatures` compares it.
pub fn tapped_creatures_you_control(q: &dyn Query, player: PlayerId) -> usize {
    q.permanents_of(player).into_iter().filter(|&id| q.obj(id).tapped && q.chars(id).is(CardType::Creature)).count()
}

/// "The number of attacking creatures" (CR 508.1k, 611.2c): every creature attacking right now, whoever controls it, counted as
/// the ability resolves. Marshal of the Lost and Raffine, Scheming Seer count it for their triggers, Jazal Goldmane for its pump.
pub fn attacking_creatures(q: &dyn Query) -> usize {
    q.state().battlefield().iter().filter(|&&id| q.is_attacking(id) && q.chars(id).is(CardType::Creature)).count()
}

/// "The number of [subtype]s on the battlefield" (CR 109.2, 205.3): every permanent of that subtype whoever controls it, a creature
/// or not, read through the layers, so a changeling counts for each creature type. Priest of Titania's Elves, Brightstone Ritual's
/// Goblins, Airborne Aid's Birds and Cloudpost's and Glimmerpost's Loci are such counts; the caller reads the word through its
/// source's text (`Query::words`).
pub fn permanents_with_subtype_on_the_battlefield(q: &dyn Query, subtype: Subtype) -> usize {
    q.state().battlefield().iter().filter(|&&id| q.chars(id).has_subtype(subtype)).count()
}

/// "The number of [subtype]s [player] controls" (CR 205.3, 109.4): every permanent of that subtype they control, read through
/// the layers, so a changeling counts for each creature type. Beorn the Fierce's Bears, The Notary Hobbits' Halflings, Gloom Ripper's Elves
/// and Desert's Due's Deserts are such counts.
pub fn permanents_with_subtype_you_control(q: &dyn Query, player: PlayerId, subtype: Subtype) -> usize {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).has_subtype(subtype)).count()
}

/// "[Subtype]s with different names [player] controls" (CR 201.2a-b): the largest set of the permanents of the subtype they
/// control no two of which share a name, each judged on what it is now; one with no name (face down, CR 708.2a) is in no such
/// set. Maze's End (Gates) and Liliana's Contract (Demons) print it.
pub fn subtype_permanents_with_different_names(q: &dyn Query, player: PlayerId, subtype: Subtype) -> usize {
    let names: Vec<Vec<&'static str>> = q
        .permanents_of(player)
        .into_iter()
        .filter(|&id| q.chars(id).has_subtype(subtype))
        .map(|id| library::object_names(q, id))
        .collect();
    select::largest_name_set(&names).len()
}

/// "The number of creatures with defender [player] controls" (CR 109.4, 702.3): every permanent they control that is a creature
/// and has defender, both read through the layers. The count of Axebane Guardian, Blight Pile and Overgrown Battlement.
pub fn creatures_with_defender_you_control(q: &dyn Query, player: PlayerId) -> usize {
    q.permanents_of(player).into_iter().map(|id| q.chars(id)).filter(|c| c.is(CardType::Creature) && c.keywords.has(Keyword::Defender)).count()
}

/// "Mounts and Vehicles [player] controls" (CR 205.3, 109.4): every permanent of either subtype they control, read through the
/// layers, each once - a creature that is somehow both a Mount and a Vehicle counts only once (Road Rage's ruling). The count of
/// Road Rage and, less the Vehicle itself, of Spire Mechcycle's exhaust ability. Both subtypes are read through `source`'s words (CR 612).
pub fn mounts_and_vehicles_you_control(q: &dyn Query, source: ObjectId, player: PlayerId) -> Vec<ObjectId> {
    q.permanents_of(player).into_iter().filter(|&id| is_mount_or_vehicle(q, source, id)).collect()
}

/// "[A] Mount or Vehicle" (CR 205.3, 301.7): whether `id` - a permanent or a card in any zone - has either subtype as the layers
/// give it, both read through `source`'s words (CR 612). Interface Ace (what it crews or saddles with toughness), Push the Limit
/// (the Mount and Vehicle cards in a graveyard) and Spire Mechcycle (the permanent it taps) ask it.
pub fn is_mount_or_vehicle(q: &dyn Query, source: ObjectId, id: ObjectId) -> bool {
    let (mount, vehicle) = (q.words(source).subtype(Subtype::Mount), q.words(source).subtype(Subtype::Vehicle));
    let subtypes = q.chars(id).subtypes;
    subtypes.has(mount) || subtypes.has(vehicle)
}

/// "The number of lands [player] controls": every land on the battlefield they control, read through the layers. Beza, the
/// Bounding Spring, Consult the Star Charts, Fabled Passage, Pillage the Bog and Emeritus of Abundance count it exactly so.
pub fn lands_you_control(q: &dyn Query, player: PlayerId) -> usize {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Land)).count()
}

/// "The number of nonbasic lands [player] controls": the lands they control with no basic supertype (CR 205.4a), as the layers
/// have them now, so counted as the effect that asks is applied (CR 608.2h). Anathemancer, Sunspine Lynx and Omega, Heartless
/// Evolution count it.
pub fn nonbasic_lands_controlled(q: &dyn Query, player: PlayerId) -> usize {
    let nonbasic_land = |id: ObjectId| {
        let c = q.chars(id);
        c.is(CardType::Land) && !c.supertypes.basic
    };
    q.permanents_of(player).into_iter().filter(|&id| nonbasic_land(id)).count()
}

/// "If an opponent controls more lands than you" (CR 603.4, 109.4): the intervening "if" of an ability, true while some
/// opponent controls more lands than the ability's controller, lands read through the layers. Checked as the ability would
/// trigger and again as it resolves. Land Tax, Sunstar Expansionist and Ticket Tortoise print it.
pub fn an_opponent_controls_more_lands(q: &dyn Query, asker: &Asker) -> bool {
    let ours = lands_you_control(q, asker.controller);
    q.state().opponents(asker.controller).any(|opponent| lands_you_control(q, opponent) > ours)
}

/// "If you control N or more lands" / "Activate only if you control N or more lands": the asker's controller controls at
/// least `N` lands (CR 109.5). Vraska, the Cutting Glare (6), Emeritus of Abundance (8), Temple of the False God and Cryptic
/// Caves (5) and Dragonmaster Outcast (6) ask it.
pub fn you_control_at_least_n_lands<const N: usize>(q: &dyn Query, asker: &Asker) -> bool {
    lands_you_control(q, asker.controller) >= N
}

/// "If you control a creature with flying" / "Activate only if you control a creature with flying" (CR 109.5, 702.9): the asker's
/// controller controls a creature that has flying as the layers give it now. Lofty Denial and Celestial Enforcer ask it.
pub fn you_control_a_creature_with_flying(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| targets::has_flying_creature(q, id))
}

/// "As long as you control a Gideon planeswalker" / "Activate only if you control a Gideon planeswalker" (CR 109.5, 604.1): the
/// asker's controller controls a permanent that is a planeswalker of the Gideon type, Gideon read through the source's words
/// (CR 612.2). Gideon of the Trials's emblem and Companion of the Trials print it.
pub fn you_control_a_gideon_planeswalker(q: &dyn Query, asker: &Asker) -> bool {
    let gideon = q.words(asker.source).subtype(Subtype::Gideon);
    q.state().battlefield().iter().any(|&id| {
        q.controller(id) == asker.controller && q.chars(id).has_subtype(gideon) && q.chars(id).is(CardType::Planeswalker)
    })
}

/// Deals damage to the target in `slot`, if it is still legal.
pub fn damage_target(g: &mut dyn Game, item: &StackItem, slot: usize, amount: u32) {
    if g.target_legal(item, slot) {
        g.damage(item.object, g.state().target(item, slot), amount);
    }
}

/// "[Source] deals `amount` damage to each of [up to N / one or two] targets" (CR 120.3, 608.2b): every target of the resolving
/// item that is still legal is dealt `amount` by the item's source, all together as one event. A target that has become
/// illegal is left out. Prismari Charm, Batroc the Leaper and Way of the Warlord print it.
pub fn damage_each_target(g: &mut dyn Game, item: &StackItem, amount: u32) {
    let hits: Vec<(ObjectId, Target, u32)> =
        (0..item.target_count as usize).filter(|&slot| g.target_legal(item, slot)).map(|slot| (item.object, g.state().target(item, slot), amount)).collect();
    g.damage_together(&hits);
}

/// Deals each target of the resolving item its own share of the damage it was divided into (CR 601.2d, 120.3): "N damage
/// divided as you choose among [targets]". The shares were fixed as the spell or ability was put on the stack, a target
/// that has since become illegal is left out with its share (CR 608.2b), and the rest is dealt together as one event.
/// Pyrokinesis, Fire Covenant, Fury and Shatterskull Smashing print it.
pub fn damage_divided(g: &mut dyn Game, item: &StackItem) {
    let hits: Vec<(ObjectId, Target, u32)> = (0..item.target_count as usize)
        .filter(|&slot| g.target_legal(item, slot) && g.state().share(item, slot) > 0)
        .map(|slot| (item.object, g.state().target(item, slot), g.state().share(item, slot)))
        .collect();
    g.damage_together(&hits);
}

/// Puts on each target of the resolving item its own share of the counters it was divided into (CR 601.2d, 122.1):
/// "distribute N [kind] counters among [targets]". The shares were fixed as the spell or ability was put on the stack, a
/// target that has since become illegal is left out and its counters are lost (CR 608.2b). That each target gets at least
/// one is the announcement's rule (the core's `Divide`), not asked again here. The counters are put on all the targets at
/// once (CR 608.2, 101.4: one event, CR 603.2c). Court of Garenbrig and Elusive Otter's Grove's Bounty print it.
pub fn counters_divided(g: &mut dyn Game, item: &StackItem, kind: CounterKind) {
    let mut puts: Vec<(ObjectId, CounterKind, i32)> = Vec::new();
    for slot in 0..item.target_count as usize {
        if let Some(object) = targets::object(g, item, slot)
            && g.state().share(item, slot) > 0
        {
            puts.push((object, kind, g.state().share(item, slot) as i32));
        }
    }
    g.add_counters_together(&puts);
}

/// A one-color choice (CR 105.1), asked of `player`.
pub fn choose_color(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Color, Suspend> {
    choose_color_for(g, player, source, ColorUse::Any)
}

/// A one-color choice (CR 105.1) with what it is for said (`ColorUse`): "a color that benefits you" (Heraldic Banner, Sunken
/// Citadel) or the color of mana to add (Deathrite Shaman, Ashling Rekindled, Boommobile).
pub fn choose_color_for(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: ColorUse) -> Result<Color, Suspend> {
    choose_color_among(g, player, source, ColorSet(0b11111), purpose)
}

/// One color of `choices`, asked of `player`, with what it is for said (`ColorUse`): "a color other than green" (Thriving Grove),
/// the color word that replaces another (Sleight of Mind).
pub fn choose_color_among(g: &mut dyn Game, player: PlayerId, source: ObjectId, choices: ColorSet, purpose: ColorUse) -> Result<Color, Suspend> {
    // The core holds the answer to the question: exactly one of `choices` (`validate`).
    let Answer::Colors(colors) = g.ask(player, RequestKind::ChooseColors { source, choices, count: 1, purpose })? else {
        unreachable!("the core answers a color choice with colors")
    };
    Ok(colors[0])
}

/// "The color or colors of your choice" (CR 105.1, 608.2d): one to five of the five colors, asked of `player` in one question.
/// The options are `card`'s first five `labels`, in the order white, blue, black, red, green (color names that are options
/// of the choice, not words of the card's rules text). Dream Coat, Govern the Guildless and Shyft print it.
pub fn choose_one_or_more_colors(g: &mut dyn Game, player: PlayerId, source: ObjectId, card: CardId) -> Result<ColorSet, Suspend> {
    let Answer::Modes(picked) = g.ask(
        player,
        RequestKind::ChooseModes {
            source,
            modes: (0..5u8).map(|n| Label::Card(card, n)).collect(),
            eligible: (0..5u8).collect(),
            count: 1,
            at_most: 5,
            affordable: Vec::new(),
            additional_cost: false,
            repeat: false,
            pawprints: Vec::new(),
        },
    )? else {
        unreachable!("the core answers a choice of modes with modes")
    };
    Ok(picked.into_iter().fold(ColorSet::NONE, |set, index| set.with(Color::ALL[usize::from(index)])))
}

/// "Target creature becomes the color or colors of your choice until end of turn" (CR 105.3, 613.1e): chosen as the ability
/// resolves (CR 608.2d), and the new colors replace all the target had. With the target illegal nothing is chosen (CR 608.2b).
/// Govern the Guildless (forecast) and Quickchange print it.
pub fn target_creature_becomes_chosen_colors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let colors = choose_one_or_more_colors(g, item.controller, item.object, item.ability.card)?;
    g.add_effect(item.object, creature, EffectKind::SetColors(colors), Duration::EndOfTurn);
    Ok(())
}

/// "`count` mana in any combination of [colors]" (CR 106.1b): a color for each mana, among `choices`, repeats allowed,
/// asked of `player` in one question. Manamorphose, Orcish Lumberjack, Relic of Sauron, Sunken Ruins, Vivi Ornitier,
/// Coalition Relic, Wizard's Rockets, Desolation of Smaug and Sarkhan, Fireblood ask it.
pub fn choose_colors(g: &mut dyn Game, player: PlayerId, source: ObjectId, choices: ColorSet, count: u32) -> Result<Vec<Color>, Suspend> {
    // The core holds the answer to the question: `count` colors, each among `choices` (`validate`).
    let Answer::Colors(colors) = g.ask(player, RequestKind::ChooseColors { source, choices, count, purpose: ColorUse::AddMana })? else {
        unreachable!("the core answers a color choice with colors")
    };
    Ok(colors)
}

/// `searcher` searches the library of `owner` (CR 701.23, 701.23f; the two are the same player for "search your
/// library") for up to `count` cards (exactly as many as can be found, when not `optional`) that pass `eligible`, asked as
/// `library::search` asks with the rule that says so: `select::up_to(count)` (any number for a `count` of `ANY_NUMBER`) or
/// `select::as_many_as_can(count)` of the cards `eligible` passes. A search for zero cards, as Settle the Wreckage can make,
/// finds nothing and is still a search, the library shown (CR 701.23a). Kept for existing cards; new cards use `library::search` (or the
/// `library::find_to_*` wrappers) with a rule from `select`.
pub fn search_library(
    g: &mut dyn Game,
    searcher: PlayerId,
    owner: PlayerId,
    source: ObjectId,
    destination: SearchDestination,
    count: u32,
    optional: bool,
    eligible: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<Vec<ObjectId>, Suspend> {
    let library = library::searched_cards(g, owner);
    let can: Vec<ObjectId> = library.iter().copied().filter(|&c| eligible(g, c)).collect();
    let count = if count == 0 {
        select::Count::UpTo(0)
    } else if optional && count == ANY_NUMBER {
        select::ANY_NUMBER
    } else if optional {
        select::up_to(count)
    } else {
        select::as_many_as_can(count)
    };
    library::search(g, searcher, owner, source, destination, Selection::listed(count, &library, can))
}

/// The count of a search for "any number of [cards]" (`search_library`, `library::Find::ONE.up_to(ANY_NUMBER)`). Kept for
/// existing cards; new cards use `select::ANY_NUMBER`.
pub const ANY_NUMBER: u32 = u32::MAX;

/// The top `count` cards of a player's library, top first: a token put there is no card (CR 108.2b,
/// `GameState::library_cards`).
pub fn top_of_library(g: &dyn Query, player: PlayerId, count: usize) -> Vec<ObjectId> {
    g.state().library_cards(player).take(count).collect()
}

/// "Half their library, rounded up" (CR 107.1a): the number of cards, counted as the ability or spell resolves. Ulamog, the Defiler
/// exiles that many from the top; Kitsune's Technique and Terisian Mindbreaker mill them.
pub fn half_of_library_rounded_up(g: &dyn Query, player: PlayerId) -> u32 {
    g.state().zone(Zone::library(player)).len().div_ceil(2) as u32
}

/// "[It] gets +P/+T until end of turn" (CR 611.2): a continuous effect from the resolving ability's source.
pub fn pump(g: &mut dyn Game, source: ObjectId, creature: ObjectId, power: i32, toughness: i32) {
    if g.is_on_battlefield(creature) && g.obj(creature).became.is_none() {
        g.add_effect(source, creature, EffectKind::Pump(power, toughness), Duration::EndOfTurn);
    }
}

/// "[It] gains haste until end of turn" (CR 611.2, 702.10): a continuous effect from the resolving ability's source. Devastating Onslaught and Song of Totentanz print it.
pub fn haste_until_end_of_turn(g: &mut dyn Game, source: ObjectId, creature: ObjectId) {
    if !g.is_on_battlefield(creature) {
        return;
    }
    effects::gain_until_end_of_turn(g, source, creature, Keyword::Haste);
}

/// "[It] gains trample until end of turn" (CR 611.2, 702.19): a continuous effect from the resolving spell or ability's source.
/// Ancestral Anger, Berserk and Fists of Flame print it.
pub fn trample_until_end_of_turn(g: &mut dyn Game, source: ObjectId, creature: ObjectId) {
    effects::gain_until_end_of_turn(g, source, creature, Keyword::Trample);
}

/// "The number of artifacts you control": the artifacts `player` controls as it is read (a resolving spell's or ability's X is
/// counted once, as it resolves, CR 608.2h). Aerid Konstrari, Craterclaw Colossus, Dowsing Device, Fomori Vault, Override and Tolarian Academy print it, and Mox Opal and Inventor's Fair's metalcraft
/// count it against three. (Adaptive Omnitool and Cranial Plating count through the layers of a static ability, which is a `LayerQuery`, not a `Query`.)
pub fn artifacts_you_control(q: &dyn Query, player: PlayerId) -> usize {
    q.permanents_of(player).into_iter().filter(|&id| q.chars(id).is(CardType::Artifact)).count()
}

/// Metalcraft (CR 207.2c), "if you control three or more artifacts", as the condition of an ability: "you" is the ability's
/// controller, and the artifacts are counted through the layers whenever the condition is asked. On an activated ability it is
/// "activate only if" (CR 602.5b), on a triggered one the intervening "if" (CR 603.4). Mox Opal, Argent Sphinx and Bleak Coven
/// Vampires print it. (A static ability's metalcraft is `statics::itself_with_metalcraft`.)
pub fn metalcraft(q: &dyn Query, asker: &Asker) -> bool {
    artifacts_you_control(q, asker.controller) >= 3
}

/// "If you control an enchantment": `player` controls at least one enchantment permanent now, its types read through the layers,
/// whenever the caller asks: as Roadside Reliquary's second draw and Taken by Nightmares's scry resolve (CR 608.2c), and as
/// Geistlight Snare's total cost is determined (CR 601.2f).
pub fn you_control_an_enchantment(q: &dyn Query, player: PlayerId) -> bool {
    q.permanents_of(player).into_iter().any(|id| q.chars(id).is(CardType::Enchantment))
}

/// "If you control an artifact or enchantment" (CR 603.4): whether the ability's controller controls an artifact or an enchantment as it is
/// asked, types read through the layers; the ability's own source counts if it is one. Stone Haven Pilgrim and Moonlit Scavengers print it
/// as an intervening "if".
pub fn you_control_an_artifact_or_enchantment(q: &dyn Query, asker: &Asker) -> bool {
    q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).is(CardType::Artifact) || q.chars(id).is(CardType::Enchantment))
}

/// Scry N (CR 701.22): look at the top N cards of your library, put any number on the bottom in any order and the
/// rest back on top in any order. Nothing is asked of an empty library. Undercity's Lost Well prints "scry 2".
///
/// The scry is then recorded (`Event::Scried`), for "whenever you scry": once the process is complete, even if some or
/// all of it was impossible, an empty library included (CR 701.22d). Scry 0 is no scry: nothing is looked at and no
/// event occurs (CR 701.22b). What changes how many are scried applies first (CR 614.1a, `Game::scry_count`). Every
/// card that scries goes through here, or through `scry_at_once` for several players.
pub fn scry(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize) -> Result<(), Suspend> {
    if count == 0 {
        return Ok(());
    }
    let count = g.scry_count(player, count_u32(count)) as usize;
    let looked = top_of_library(g, player, count);
    let placements = scry_placements(g, player, source, &looked)?;
    finish_scry(g, player, count, looked.len(), &placements);
    Ok(())
}

/// Where a scrying `player` puts the cards they `looked` at: on top and on the bottom of their library, each in order. Nothing is asked
/// where there are none.
fn scry_placements(g: &mut dyn Game, player: PlayerId, source: ObjectId, looked: &[ObjectId]) -> Result<Vec<Vec<ObjectId>>, Suspend> {
    if looked.is_empty() {
        return Ok(Vec::new());
    }
    let end = |kind| Destination { kind, min: 0, max: u32::MAX, eligible: looked.to_vec() };
    let ask = RequestKind::DistributeCards {
        source,
        cards: looked.to_vec(),
        destinations: vec![end(DestinationKind::LibraryTop), end(DestinationKind::LibraryBottom)],
        may_shuffle: false,
    };
    Ok(if let Answer::Placements { placements, .. } = g.ask(player, ask)? { placements } else { Vec::new() })
}

/// The cards a scry of `count` `looked` at go where `player` put them, and the scry is recorded.
fn finish_scry(g: &mut dyn Game, player: PlayerId, count: usize, looked: usize, placements: &[Vec<ObjectId>]) {
    if let [top, bottom] = placements {
        g.arrange_library(player, top, bottom);
    }
    g.scried(player, count_u32(count), count_u32(looked));
}

/// Several `players`, in turn order from the active player, scry `count` at once (CR 701.22c): each looks at the top cards of their
/// own library at the same time, they decide where to put them in that order, and then all the cards move at the same time. A player
/// who leaves the game meanwhile scries nothing (CR 800.4a). `players::each_may_scry` ends in it.
pub fn scry_at_once(g: &mut dyn Game, players: &[PlayerId], source: ObjectId, count: usize) -> Result<(), Suspend> {
    if let &[only] = players {
        return scry(g, only, source, count);
    }
    if count == 0 {
        return Ok(());
    }
    // How many each of them scries, once what changes the number has applied (CR 614.1a), before any card is looked at.
    let mut counts = Vec::new();
    for &player in players {
        if players::reached(g, player) {
            counts.push((player, g.scry_count(player, count_u32(count)) as usize));
        }
    }
    let mut scries: Vec<(PlayerId, usize, Vec<ObjectId>, Vec<Vec<ObjectId>>)> = Vec::new();
    for (player, count) in counts {
        if players::reached(g, player) {
            let looked = top_of_library(g, player, count);
            g.look_at(player, &looked);
            scries.push((player, count, looked, Vec::new()));
        }
    }
    let scrying: Vec<PlayerId> = scries.iter().map(|s| s.0).collect();
    players::each_in_turn(g, &scrying, |g, player| {
        if let Some((_, _, looked, placements)) = scries.iter_mut().find(|s| s.0 == player) {
            *placements = scry_placements(g, player, source, looked)?;
        }
        Ok(())
    })?;
    let mut still = Vec::new();
    for scry in scries {
        if players::reached(g, scry.0) {
            still.push(scry);
        }
    }
    instruction(g, |g| {
        for (player, count, looked, placements) in &still {
            finish_scry(g, *player, *count, looked.len(), placements);
        }
    });
    Ok(())
}

/// Surveil N (CR 701.25): look at the top N cards of your library, put any number into your graveyard (together, their
/// owner arranging them as they arrive when the order can matter, CR 404.3) and the rest back on top in any order. Nothing is asked of an empty
/// library. Second card: Consider, Thought Monitor's surveil, any "surveil 2".
pub fn surveil(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize) -> Result<(), Suspend> {
    surveil_into_graveyard(g, player, source, count).map(|_| ())
}

/// `surveil`, saying which cards it put into the graveyard (the new objects, those that really arrived there: a
/// replacement effect may have sent one elsewhere) for text that goes on to speak of them ("if you put a card ... into
/// your graveyard this way"). Enlightened Confidant prints it.
///
/// The surveil is then recorded (`Event::Surveilled`), for "whenever you surveil": once the process is complete, even if
/// some or all of it was impossible, an empty library included (CR 701.25d). Surveil 0 is no surveil: nothing is looked
/// at and no event occurs (CR 701.25c). Every card that surveils goes through here.
pub fn surveil_into_graveyard(
    g: &mut dyn Game,
    player: PlayerId,
    source: ObjectId,
    count: usize,
) -> Result<Vec<ObjectId>, Suspend> {
    if count == 0 {
        return Ok(Vec::new());
    }
    let looked = top_of_library(g, player, count);
    let mut binned = Vec::new();
    if !looked.is_empty() {
        let ask = RequestKind::DistributeCards {
            source,
            cards: looked.clone(),
            destinations: vec![
                Destination { kind: DestinationKind::LibraryTop, min: 0, max: u32::MAX, eligible: looked.clone() },
                Destination { kind: DestinationKind::Graveyard, min: 0, max: u32::MAX, eligible: looked.clone() },
            ],
            may_shuffle: false,
        };
        if let Answer::Placements { placements, .. } = g.ask(player, ask)? {
            let moves: Vec<(ObjectId, Zone)> = placements[1].iter().map(|&c| (c, Zone::graveyard(player))).collect();
            let moved = g.move_together(&moves, MoveReason::Surveil);
            binned = moved.into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Graveyard)).collect();
            g.arrange_library(player, &placements[0], &[]);
        }
    }
    g.surveilled(player, count_u32(count), count_u32(looked.len()));
    Ok(binned)
}

/// What "becomes a P/T [colors] [subtypes] [types] creature with [keywords]" makes of a permanent (CR 205.1b, 613.1).
/// `colors` is `None` when the text names none ("becomes a 4/4 artifact creature"): the permanent keeps its own.
/// `subtypes` are the creature types the text names, read through the permanent's words (CR 612), and empty when it
/// names none; "with all creature types" gives it every one besides (layer 4). `types` are the card types the text names
/// beside Creature, `TypeSet::NONE` for a plain "creature": Inkmoth Nexus ("a 1/1 Phyrexian Blinkmoth artifact
/// creature"), Blinkmoth Nexus and Mishra's Factory print "artifact creature", and so do Firdoch Core and Iron Man Armor,
/// which are artifacts already.
pub struct Animation<'a> {
    pub power: i32,
    pub toughness: i32,
    pub colors: Option<ColorSet>,
    /// Card types added beside Creature (layer 4).
    pub types: TypeSet,
    /// Creature types added (layer 4): two for "Construct Hero" (Iron Man Armor) and "Phyrexian Blinkmoth" (Inkmoth
    /// Nexus), one for "Horror" (Restless Cottage).
    pub subtypes: &'a [Subtype],
    /// "with all creature types" (CR 205.3m): Mutavault, Soulstone Sanctuary.
    pub all_creature_types: bool,
    /// The text makes it "a [creature types] artifact creature" and does not say it is still what it was, so the creature
    /// types it names replace those it had, while its card types and other subtypes stay (CR 205.1b): Iron Man Armor ("a
    /// 0/0 Construct Hero artifact creature"), Chimeric Staff ("an X/X Construct artifact creature"). A text that says "It's
    /// still a land" (Inkmoth Nexus, Mishra's Factory) keeps all its subtypes and leaves this false.
    pub replaces_creature_types: bool,
    pub keywords: Keywords,
    /// A triggered or activated ability the permanent is given for the duration (CR 613.1f), if the text gives one.
    pub ability: Option<AbilityRef>,
}

/// "[Until end of turn,] this land becomes a P/T [colors] [subtypes] [types] creature with [keywords]. It's still a land",
/// for the `duration` the text gives (Great Hall of the Biblioplex has none: `Duration::Indefinite`): the creature type and
/// any other card types the text names are added (layer 4) with its subtypes or all creature types, the colors replace
/// its own (5), the keywords and the ability are granted (6) and the base power and toughness set (7b), so counters and
/// pumps count on top. Celestial Colonnade and Creeping Tar Pit print it until end of turn, Firdoch Core names no colors
/// or creature type and leaves those two out, Inkmoth Nexus adds the artifact type and two creature types, and Great Hall
/// of the Biblioplex gives a triggered ability.
pub fn animate(g: &mut dyn Game, source: ObjectId, permanent: ObjectId, a: &Animation, duration: Duration) {
    if !g.is_on_battlefield(permanent) || g.obj(permanent).became.is_some() {
        return;
    }
    // Each part of "becomes a P/T ... creature with ..." is one instruction (`Game::one_instruction`): the state triggers
    // judge the permanent animated, not part-way.
    let _ = g.one_instruction(&mut |g| {
        g.add_effect(source, permanent, EffectKind::AddTypes(a.types.with(CardType::Creature)), duration);
        if a.replaces_creature_types {
            g.add_effect(source, permanent, EffectKind::LoseAllCreatureTypes, duration);
        }
        for &subtype in a.subtypes {
            g.add_effect(source, permanent, EffectKind::AddSubtype(subtype), duration);
        }
        if a.all_creature_types {
            g.add_effect(source, permanent, EffectKind::AddAllCreatureTypes, duration);
        }
        if let Some(colors) = a.colors {
            g.add_effect(source, permanent, EffectKind::SetColors(colors), duration);
        }
        g.add_effect(source, permanent, EffectKind::AddKeywords(a.keywords), duration);
        if let Some(ability) = a.ability {
            g.add_effect(source, permanent, EffectKind::AddAbility(ability), duration);
        }
        g.add_effect(source, permanent, EffectKind::SetPt(a.power, a.toughness), duration);
        Ok(())
    });
}

/// Whether two objects share a name (CR 201.2): an object with two names (a split or double-faced card, "A // B") shares
/// one with anything that has either, a Room on the battlefield has those of its unlocked doors alone (CR 709.5), and a
/// copy has the name it copies (`library::object_names`). Echoing Return, Echoing Ruin and Echoing Truth print "all other
/// [things] with the same name as that [thing]", and Bloodbond March, Deadly Cover-Up and Dual Nature "with the same name".
pub fn same_name(q: &dyn Query, a: ObjectId, b: ObjectId) -> bool {
    let theirs = library::object_names(q, b);
    library::object_names(q, a).iter().any(|name| theirs.contains(name))
}

/// The most of these objects with the same name as one another (CR 201.2a: a group has the same name if one name is common
/// to all of it, so this counts name by name, never object against object - a Room with both doors unlocked shares a name
/// with each of two Rooms that share none with each other). An object with two names is counted under both, one with no name
/// under neither. Endless Atlas asks it of lands, Mechanized Production of artifacts (Chrome Replicator prints it too).
pub fn most_with_the_same_name(q: &dyn Query, objects: &[ObjectId]) -> usize {
    let mut count: std::collections::BTreeMap<&'static str, usize> = Default::default();
    for &id in objects {
        let mut names = library::object_names(q, id);
        names.sort_unstable();
        names.dedup();
        for name in names {
            *count.entry(name).or_default() += 1;
        }
    }
    count.into_values().max().unwrap_or(0)
}

/// Explore (CR 701.44): the permanent's controller reveals the top card of their library; a land goes into their hand,
/// otherwise (a nonland card, or no card at all) the permanent gets a +1/+1 counter (if it is still the permanent it was) and they
/// may put the card into their graveyard. The permanent has explored once that is done, even if all of it was impossible
/// (CR 701.44b): `Event::Explored` is recorded then, naming the controller it had (a permanent that has left the battlefield
/// is read as it last was, CR 701.44c) and whether the revealed card was a land card, for "whenever a creature you control
/// explores [a land card]". Fanatical Offering's Map token, Seasoned Dungeoneer and Amalia Benavides Aguirre explore it.
pub fn explore(g: &mut dyn Game, permanent: ObjectId) -> Result<(), Suspend> {
    g.would_explore(permanent);
    let who = g.obj(permanent).controller;
    let top = top_of_library(g, who, 1).first().copied();
    let mut revealed = ExploreReveal::Nothing;
    if let Some(top) = top {
        g.reveal(who, &[top]);
        // Judged as it was revealed, whatever becomes of it (Nicanzil, Current Conductor's ruling).
        revealed = if g.chars(top).is(CardType::Land) { ExploreReveal::Land } else { ExploreReveal::Nonland };
    }
    if revealed == ExploreReveal::Land {
        if let Some(top) = top {
            g.move_together_revealed(&[(top, Zone::hand(who))], MoveReason::Other);
        }
    } else {
        // "Otherwise": a nonland card, or no card at all when the library is empty (CR 701.44a-b).
        if is_live(g, permanent) && g.is_on_battlefield(permanent) {
            g.add_counters(permanent, CounterKind::PlusOne, 1);
        }
        if let Some(top) = top {
            if matches!(g.ask(who, RequestKind::May { source: top, purpose: Purpose::PutIntoGraveyard })?, Answer::Yes) {
                g.move_to(top, Zone::graveyard(who));
            }
        }
    }
    g.explored(permanent, who, revealed);
    Ok(())
}

/// "Look at the top `count` cards of your library. You may reveal a noncreature, nonland card from among them and put
/// it into your hand. Put the rest on the bottom of your library in a random order." Narset, Parter of Veils' -2 and
/// Thundertrap Trainer's enters ability. With no such card among them nobody is asked.
pub fn look_for_noncreature_nonland(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize) -> Result<(), Suspend> {
    look_for_one(g, player, source, count, |chars| !chars.is(CardType::Creature) && !chars.is(CardType::Land))
}

/// "Look at the top `count` cards of your library. You may reveal a creature or land card from among them and put it
/// into your hand. Put the rest on the bottom of your library in a random order." Once Upon a Time. With no such card
/// among them nobody is asked.
pub fn look_for_creature_or_land(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize) -> Result<(), Suspend> {
    look_for_one(g, player, source, count, |chars| chars.is(CardType::Creature) || chars.is(CardType::Land))
}

/// "Look at the top `count` cards of your library. You may reveal a[n] `kind` card from among them and put it into your hand. Put the
/// rest on the bottom of your library in a random order." Case File Auditor (an enchantment, of six), Rutherford, Upgraded Ensign (an
/// artifact, of six) and Mycoid Maze (a creature, of four). With no such card among them nobody is asked.
pub fn look_for_card_type(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize, kind: CardType) -> Result<(), Suspend> {
    look_for_one(g, player, source, count, |chars| chars.is(kind))
}

/// The look the three above make: one card `wanted` may go to the hand, the rest to the bottom at random.
fn look_for_one(g: &mut dyn Game, player: PlayerId, source: ObjectId, count: usize, wanted: impl Fn(&Chars) -> bool) -> Result<(), Suspend> {
    library::look_at_top(g, player, source, count, (0, 1), true, wanted, library::Rest::BottomRandom)?;
    Ok(())
}

/// "[Players] shuffle their hand and graveyard into their library, then draw seven cards": the hands and graveyards of
/// `players` (in turn order from the active player, CR 101.4) move together (CR 701.24), each of their libraries is shuffled,
/// and each of them draws seven in that order; nobody is asked. Echo of Eons, Timetwister, Time Spiral and Day's Undoing pass
/// every player; Weftwalking (its controller) and Turtles in Time (those who chose to) pass some.
pub fn shuffle_hands_and_graveyards_in_and_draw_seven(g: &mut dyn Game, players: &[PlayerId]) {
    shuffle_hands_and_graveyards_in(g, players);
    for &p in players {
        g.draw(p, 7);
    }
}

/// "[Players] shuffle their hand and graveyard into their library" (CR 701.24, 101.4), the first half of
/// `shuffle_hands_and_graveyards_in_and_draw_seven`: every card in one move, then each library shuffled in the order given. A library
/// is shuffled even when its owner's hand and graveyard are empty (CR 701.24d). Temporal Cascade prints it alone, as a mode.
pub fn shuffle_hands_and_graveyards_in(g: &mut dyn Game, players: &[PlayerId]) {
    let mut cards: Vec<ObjectId> = Vec::new();
    for &p in players {
        cards.extend(g.state().zone(Zone::hand(p)).iter().copied().chain(g.state().graveyard_cards(p)));
    }
    g.put_into_library(&cards, LibraryPlace::Top);
    for &p in players {
        g.shuffle(p);
    }
}

const SHUFFLE_IN: Question = Question::new("ShuffleIn", "shuffle your hand and graveyard into your library?", "Chosen as the spell resolves", "Shuffle", "Don't");

/// "Each player may shuffle their hand and graveyard into their library. Each player who does draws seven cards": each player in turn
/// order from the active player still in the game chooses, knowing the choices before theirs (CR 101.4b,
/// `players::each_in_turn`); the hands and graveyards of those who said yes
/// move together (CR 701.24), their libraries are shuffled, and each of them draws seven in turn order. The spell is still on the
/// stack, so it is in neither pile. Turtles in Time (after its creatures return) and Step Between Worlds print it.
pub fn each_player_may_shuffle_hand_and_graveyard_in_and_draw_seven(g: &mut dyn Game, source: ObjectId) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut shuffling: Vec<PlayerId> = Vec::new();
    players::each_in_turn(g, &players, |g, p| {
        if effects::ask_may(g, p, source, Purpose::Ask(&SHUFFLE_IN))? {
            shuffling.push(p);
        }
        Ok(())
    })?;
    shuffle_hands_and_graveyards_in_and_draw_seven(g, &shuffling);
    Ok(())
}

/// Hideaway N (CR 702.75a): look at the top N cards of the library, exile one of them (exactly one, with fewer than N
/// cards it is one of those there are), and put the rest on the bottom in a random order. The exiled card is linked to
/// the resolving ability (CR 607.2a), so its own "play the exiled card" ability finds it with `Query::exiled_with`. Windbrisk Heights,
/// Shelldock Isle and Collector's Cage print it.
pub fn hideaway(g: &mut dyn Game, item: &StackItem, count: usize) -> Result<(), Suspend> {
    let (player, source) = (item.controller, item.object);
    let looked = top_of_library(g, player, count);
    if looked.is_empty() {
        return Ok(());
    }
    let ask = RequestKind::DistributeCards {
        source,
        cards: looked.clone(),
        destinations: vec![
            Destination { kind: DestinationKind::Exile, min: 1, max: 1, eligible: looked.clone() },
            Destination { kind: DestinationKind::LibraryBottom, min: 0, max: u32::MAX, eligible: looked.clone() },
        ],
        may_shuffle: false,
    };
    let mut chosen = None;
    if let Answer::Placements { placements, .. } = g.ask(player, ask)? {
        chosen = placements.first().and_then(|p| p.first().copied());
    }
    // Everything not exiled goes to the bottom in a random order, whether or not the exile itself succeeds.
    let rest: Vec<ObjectId> = looked.into_iter().filter(|&c| Some(c) != chosen).collect();
    if let Some(card) = chosen {
        // Exiled face down (CR 406.3); the player who looked at it may go on looking, and who controls the permanent may look.
        let exiled = g.exile_face_down(&[card], Some(g.linked(item)));
        g.look_at(player, &exiled);
        g.controller_may_look(&exiled);
    }
    g.bottom_in_random_order(player, &rest);
    Ok(())
}

pub mod commander;
