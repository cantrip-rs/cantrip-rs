//! One-line effects as functions a `TriggeredDef` or `ActivatedDef` can name, parameterised the way `ward::<N>` is, so
//! a card does not write a wrapper around a single `Game` call. Each acts for the ability's controller or its source.

use cantrip_api::*;

/// "Your opponents can't cast spells this turn." A rule about each player who is an opponent as it resolves (CR 102.3),
/// from every zone, until the turn ends (CR 611.2a). Activated abilities, lands and copies of spells are not casting
/// (CR 101.2, 305.1, 707.10); a spell cast before this resolves stays (it does not touch the stack). Silence and Mandate of Peace
/// print it.
pub fn opponents_cant_cast_spells_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    instruction(g, |g| {
        for opponent in opponents {
            g.add_player_effect(item.controller, item.object, EffectKind::CantCastSpellsFrom(opponent, CastZones::ALL), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Other creatures they control can't block this turn" (CR 509.1b, 611.2c): every creature the player the rule names (its `about`)
/// controls as it is read, but the one that player chose, which the spell keeps (`Game::remember_chosen_object`). It is a rule of
/// the game, so a creature that comes later is under it, and so are the rest once the chosen one has left or changed controller.
/// Goblin War Cry and Eunuchs' Intrigues print it with `target_opponent_chooses_a_creature_others_cant_block`.
pub const OTHER_CREATURES_THEY_CONTROL_CANT_BLOCK: LastingRule = LastingRule {
    text: "Other creatures they control can't block this turn.",
    rule: LastingRuleKind::CantBlock,
    applies: that_players_creatures_but_the_chosen_one,
};

fn that_players_creatures_but_the_chosen_one(q: &dyn Query, asker: &Asker, about: Target, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && about == Target::Player(q.controller(id)) && q.state().chosen_object(q.linked_to(asker)) != Some(id)
}

/// "Target opponent chooses a creature they control. Other creatures they control can't block this turn." (CR 608.2d, 509.1b,
/// 611.2c): the opponent the spell targets chooses one of their creatures (asked only when they have more than one; a sole
/// creature is it without a question). With none there is no choice, and every creature that player controls later this turn is
/// an "other" one. Goblin War Cry and Eunuchs' Intrigues print it.
pub fn target_opponent_chooses_a_creature_others_cant_block(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(opponent).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let chosen = match creatures.len() {
        0 | 1 => creatures.first().copied(),
        _ => crate::choose::select(g, opponent, item.object, Purpose::Choose, creatures, crate::select::creature_cards(crate::select::exactly(1)))?.first().copied(),
    };
    if let Some(chosen) = chosen {
        g.remember_chosen_object(g.linked(item), chosen);
    }
    g.add_lasting_rule(item, 0, Target::Player(opponent), Duration::EndOfTurn);
    Ok(())
}

/// Counter the spell carried as the trigger's subject (CR 701.6, 400.7).
/// Chalice of the Void and Presence of the Master use this.
pub fn counter_subject_spell(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(spell) = item.subject {
        g.counter(spell);
    }
    Ok(())
}

/// "Counter target spell" as a spell's or ability's whole effect (CR 701.6, 608.2b): the spell in the first target slot,
/// countered only while it is still a legal target as this resolves. Cryptic Command, Counterspell, Negate and the
/// Elemental Blasts print it.
pub fn counter_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::counter_target(g, item, 0);
    Ok(())
}

/// "Counter target spell. Its controller mills N cards." (CR 701.6, 701.17a, 608.2h): "its controller" is the player who controlled
/// the spell on the stack, read before it is countered, so a stolen spell's controller mills and not its owner; a spell that
/// can't be countered is still a legal target and its controller still mills (the rulings); a target that is no longer legal
/// does nothing at all (CR 608.2b). Didn't Say Please and Thought Collapse (three) and Psychic Strike (two) print it.
pub fn counter_first_target_then_its_controller_mills<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    g.mill(its_controller, N);
    Ok(())
}

/// "Counter target spell. If that spell is countered this way, exile it instead of putting it into its owner's graveyard" as a spell's
/// whole effect (CR 701.6a, 614.1a): the spell in the first target slot, countered only while it is still a legal target as this
/// resolves (CR 608.2b). Which spells may be targeted is the card's own. Force of Negation (noncreature), Horribly Awry (creature, mana
/// value 4 or less) and Void Shatter print it.
pub fn counter_first_target_into_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = crate::targets::object(g, item, 0) {
        g.counter_to(spell, CounterTo::Exile);
    }
    Ok(())
}

/// "Counter target spell, activated ability, or triggered ability" as a whole effect (CR 701.6, 608.2b): the object in the first
/// target slot, countered only while it is still a legal target as this resolves. Disallow and
/// Overcharged Amalgam print it; Consign to Memory and Louisoix's Sacrifice too, of the abilities and spells their targets allow.
pub fn counter_first_target_spell_or_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::counter_target_spell_or_ability(g, item, 0);
    Ok(())
}

/// "Gain control of target [permanent]" with no duration (CR 611.2a, 613.1b): the ability's controller keeps it whatever becomes of
/// the source. Dack Fayden (artifact), Coveted Falcon (a permanent you own), Govern the Guildless (a monocolored creature) and Sliver Overlord (Sliver) print it.
pub fn gain_control_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, object, item.controller, Duration::Indefinite);
    Ok(())
}

/// "Target opponent gains control of target [permanent]" with no duration (CR 108.4, 611.2a): the player in the first target slot
/// takes the permanent in the second. If either is no longer a legal target there is nobody to take it, or nothing to take
/// (CR 608.2b); the opponent can't refuse. Harmless Offering (a permanent you control) and Wrong Turn (a creature) print it.
pub fn target_opponent_gains_control_of_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(opponent), Some(permanent)) = (crate::targets::player(g, item, 0), crate::targets::object(g, item, 1)) else { return Ok(()) };
    g.gain_control(item.object, permanent, opponent, Duration::Indefinite);
    Ok(())
}

/// "Target [player] gains control of this [permanent]" with no duration (CR 611.2a, 613.1b): the player in the first target slot takes
/// the source. Nothing if that player is no longer a legal target (CR 608.2b), and a source that has left the battlefield is
/// nobody's to take (CR 400.7). Jinxed Idol, Jinxed Ring, Measure of Wickedness, Crown of Doom, Sleeper Agent, Goblin Cadets, Witch
/// Hunt, Witch Engine and Avarice Amulet print it.
pub fn target_player_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.gain_control(item.object, item.object, player, Duration::Indefinite);
    }
    Ok(())
}

/// "That [object]'s controller gains control of this [permanent]" with no duration (CR 611.2a, 608.2h), of the object the trigger is
/// about: whoever controls it as the ability resolves, or controlled it last if it has left. Contested War Zone (a creature) and
/// Crag Saurian (a source) print it.
pub fn subjects_controller_gains_control_of_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(id) = item.subject.object() {
        let controller = g.controller(id);
        g.gain_control(item.object, item.object, controller, Duration::Indefinite);
    }
    Ok(())
}

/// "You may choose new targets for target spell" (CR 115.7d-f), or "for target spell or ability", or "You may change any targets of"
/// one (CR 115.7c), the first target being it: the resolving spell's controller may leave any of its targets as they are, even illegal
/// ones, or change them to legal ones, only the final set being judged; a division stays as it was. Redirect, Deflecting Swat,
/// Insidious Will and Sideswipe print it.
pub fn choose_new_targets_for_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.choose_new_targets(item.target(0), item.controller)
}

/// "Gain control of target spell. You may choose new targets for it." (CR 112.2, 115.7d): the spell in the first target slot changes
/// controllers for as long as it is on the stack, so it resolves for its new controller, and a permanent spell's permanent enters
/// under that player's control (CR 608.3a). Then they may choose new targets for it, "you" and "an opponent" in it being read of
/// them. Nothing if the spell is no longer a legal target (CR 608.2b). Aethersnatch and Commandeer print it.
pub fn gain_control_of_target_spell_and_choose_new_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.change_controller(spell, item.controller);
    g.end_sentence();
    g.choose_new_targets(Target::Object(spell), item.controller)
}

/// "Gain control of target [permanent] ..." for each of several targets, with no duration (CR 611.2a, 613.1b): every target still
/// legal is taken, all at once (CR 608.2b), and the control lasts until the end of the game. Bilbo's Burglaring, Blatant Thievery
/// and Tempted by the Oriq print it with a slot for each opponent, Mass Manipulation with X targets.
pub fn gain_control_of_targets_for_good(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = crate::targets::legal_objects(g, item);
    g.gain_control_of_all(item.object, &permanents, item.controller, Duration::Indefinite);
    Ok(())
}

/// "Each player gains control of all creatures they own." (CR 613.1b, 108.3): for each player in turn order from the
/// controller, every creature that player owns on the battlefield comes back to them, all as one instruction, with no duration
/// (CR 611.2a). Sense the Good (Alicia Masters, Skilled Sculptor's end-step trigger) and Homeward Path's {T} ability print it.
pub fn each_player_gains_control_of_the_creatures_they_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_gains_control_of_those_they_own(g, item, |g, id| g.chars(id).is(CardType::Creature))
}

/// "Each player gains control of all [permanents] they own" (CR 613.1b, 108.3, 611.2a): every permanent on the battlefield that
/// `which` holds for, to its owner, as one instruction with no duration. A token's owner is the player who created it (CR 111.2),
/// and a player who has left the game owns nothing there (CR 800.4a). Brooding Saurian (nontoken permanents) and The Fall of Lord
/// Konda (all permanents) print it, besides the creatures of `each_player_gains_control_of_the_creatures_they_own`.
pub fn each_player_gains_control_of_those_they_own(
    g: &mut dyn Game,
    item: &StackItem,
    which: fn(&dyn Game, ObjectId) -> bool,
) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().turn_order_from(item.controller).collect();
    g.one_instruction(&mut |g| {
        for &player in &players {
            let owned: Vec<ObjectId> =
                g.state().battlefield().iter().copied().filter(|&id| g.obj(id).owner == player && which(g, id)).collect();
            g.gain_control_of_all(item.object, &owned, player, Duration::Indefinite);
        }
        Ok(())
    })
}

/// "Gain control of target creature. It becomes a [creature type] in addition to its other types." Two sentences, two
/// continuous effects: the control change (layer 2, CR 613.1b) and then, at a later timestamp, the added type `TYPE`
/// (`lands::sub(..)`; layer 4, CR 613.1d, 205.1b), read through the words of the source's text (CR 612.2). Neither has a
/// duration (CR 611.2a), so both outlast the source. The creature, for a card that goes on to say more about it; none, and
/// nothing done, when the target is illegal by now (CR 608.2b). Captivating Vampire and Sorin, Ravenous Neonate print it.
pub fn gain_control_of_target_and_add_type<const TYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Option<ObjectId> {
    let creature = crate::targets::object(g, item, 0)?;
    g.gain_control(item.object, creature, item.controller, Duration::Indefinite);
    g.end_sentence();
    let added = crate::lands::word(g, item.object, TYPE);
    g.add_effect(item.object, creature, EffectKind::AddSubtype(added), Duration::Indefinite);
    Some(creature)
}

/// "Gain control of target [permanent] for as long as you control this creature" (CR 611.2b): the ability's controller gains
/// control of its first target for the uninterrupted `Duration::WhileSourceControlled` interval. Aladdin (artifact)
/// and Thrull Champion (Thrull) print it.
pub fn gain_control_of_target_while_you_control_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let duration = Duration::WhileSourceControlled;
    instruction(g, |g| {
        g.add_effect(item.object, object, EffectKind::Control(item.controller), duration);
    });
    Ok(())
}

/// "Gain control of target [permanent] for as long as you control this [permanent] and it remains tapped" (CR 611.2b): the first target,
/// if it is still legal (CR 608.2b), for the uninterrupted `Duration::WhileSourceTappedAndControlled` interval. If the source has
/// untapped or changed hands before the ability resolves, the interval is over before it began and nothing happens. Helm of
/// Possession, Hivis of the Scale, Rubinia Soulsinger, Seasinger and Willow Satyr print it.
pub fn gain_control_of_target_while_you_control_source_and_it_is_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, object, item.controller, Duration::WhileSourceTappedAndControlled);
    Ok(())
}

/// "Gain control of all [permanents] target player controls" (CR 611.2c, 613.1b): every permanent with a card type of `TYPES`
/// (`types::..`) the first target player controls as the effect is carried out, all at once (CR 603.2c), with no duration (CR
/// 611.2a), so one that player gets later stays theirs. Nothing if the player is no longer a legal target (CR 608.2b). Emrakul, the
/// World Anew (creatures) and Gilt-Leaf Archdruid (lands) print it.
pub fn gain_control_of_all_target_player_controls<const TYPES: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let theirs: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).types.0 & TYPES != 0).collect();
    g.gain_control_of_all(item.object, &theirs, item.controller, Duration::Indefinite);
    Ok(())
}

/// "The player to your right gains control of this artifact" (CR 103.1: turns go clockwise, to each player's left, so the player
/// to your right is the one before you in turn order; in a duel, the other player). Seats emptied by players who have left the
/// game are passed over (CR 800.4a). The new control has no end (CR 611.2a, 613.1b). Nothing happens once the artifact is no
/// longer the permanent that was activated (CR 400.7). Hithlain Rope and Bucknard's Everfull Purse print it.
pub fn player_to_your_right_gains_control_of_this(g: &mut dyn Game, item: &StackItem) {
    let right = g.state().turn_order_from(item.controller).last().unwrap_or(item.controller);
    if g.is_on_battlefield(item.object) {
        g.gain_control(item.object, item.object, right, Duration::Indefinite);
    }
}

/// "[That creature] can't attack or block for as long as you control this [permanent]" (CR 508.1c, 509.1b, 611.2b): both
/// restrictions on `object` use the uninterrupted `Duration::WhileSourceControlled` interval. Extraction Specialist (the
/// creature it returned) and Possession Engine (the creature it took) print it.
pub fn cant_attack_or_block_while_you_control_source(g: &mut dyn Game, item: &StackItem, object: ObjectId) {
    let duration = Duration::WhileSourceControlled;
    instruction(g, |g| {
        g.add_effect(item.object, object, EffectKind::CantAttack, duration);
        g.add_effect(item.object, object, EffectKind::CantBlock, duration);
    });
}

/// "The number of counters on" an object (CR 122.1): counters of every kind, a +1/+1 and a -1/-1 counter both counted while
/// state-based actions have not yet removed the pair (CR 704.5q). Read from the object as it last existed if it has left the
/// battlefield (CR 608.2h). Jadzia Dax, Living Legacy and Savanti Romero, Time's Exile ask it of themselves. A count of one
/// kind is never below zero (`Obj::remove_counters` takes none past what is there), so each is taken as it is.
pub fn counters_on(q: &dyn Query, object: ObjectId) -> u32 {
    q.obj(object).counters_in_all() as u32
}

/// "Look at the top `count` cards of your library, put any number of land cards from among them onto the battlefield tapped, then
/// shuffle" (CR 401.2, 608.2c, 701.24): a library of fewer than `count` shows what it has (CR 609.3); the player sees every card and
/// may take any number of the lands (none included), which enter together, tapped (CR 110.5b, 603.6a); the rest stay in the library,
/// which is then shuffled whether or not a land was taken. Through the Forest Gate (twenty) and Famished Worldsire (its power) print it.
pub fn look_at_top_put_any_lands_onto_the_battlefield_tapped_then_shuffle(g: &mut dyn Game, you: PlayerId, source: ObjectId, count: usize) -> Result<(), Suspend> {
    let looked = crate::top_of_library(g, you, count);
    g.look_at(you, &looked);
    let rule = crate::select::land_cards(crate::select::ANY_NUMBER);
    let lands = crate::choose::select(g, you, source, Purpose::PutOntoBattlefield, looked, rule)?;
    g.put_all_onto_battlefield_as(&lands.into_iter().map(|land| (land, you, true)).collect::<Vec<_>>())?;
    g.shuffle(you);
    Ok(())
}

/// "This permanent enters with X [kind] counters on it" (CR 614.1c, 122.1), for the X it was cast with; put onto the battlefield
/// without being cast, X is 0 (CR 107.3). `KIND` is `CounterKind::X as usize`. Walking Ballista, Guiding Hydra and the ravenous
/// creatures print it with +1/+1 counters, Chalice of the Void with charge counters and Nissa, Steward of Elements with loyalty
/// counters.
pub fn enters_with_x_counters<const KIND: usize>(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[KIND] += entering.x as i32;
    Ok(())
}

/// "[This] enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it" (CR 614.1c, 601.2h): all of
/// the mana spent on the cast, the {X} part and any increase of the cost included. A permanent put onto the battlefield without
/// being cast has spent none, so it enters with none. Gyrus, Waker of Corpses and Dyadrine, Synthesis Amalgam print it.
pub fn enters_with_plus_one_counter_per_mana_spent(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += g.obj(entering.object).spent.total() as i32;
    Ok(())
}

/// "As this [permanent] enters, choose a color" (CR 614.12a), any color, kept on the permanent (CR 607.2d); a color chosen for the
/// mana it will add is `mana::aura_enters_choosing_a_color`'s. Prismatic Ward, Chromatic Armor, Psychic Allergy, Ward Sliver, Diamond
/// Mare, Prism Ring and Harsh Judgment print it.
pub fn enters_choosing_a_color(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.chosen_color = Some(crate::choose_color(g, entering.controller, entering.object)?);
    Ok(())
}

/// "As this [permanent] enters, choose two colors" (CR 614.12a, 105.1): two different ones (the 2012-10-01 ruling), the second
/// asked among the four the first leaves, kept on the permanent together (CR 607.2d) and read with `GameState::chosen_colors`. Tablet
/// of the Guilds and Seal of the Guildpact print it.
pub fn enters_choosing_two_colors(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    let first = crate::choose_color(g, entering.controller, entering.object)?;
    let others = ColorSet(0b11111 & !ColorSet::of(first).0);
    let second = crate::choose_color_among(g, entering.controller, entering.object, others, ColorUse::Any)?;
    entering.chosen_colors = Some(ColorSet::of(first).with(second));
    Ok(())
}

/// "This creature enters with a [kind] counter on it" (CR 614.1c, 122.1): `KIND` is `CounterKind::X as usize`. A shield counter
/// (Captain America, Super-Soldier) or a keyword counter (CR 122.1b: Leatherhead, Swamp Stalker's hexproof, Biting-Palm Ninja's
/// menace) are printed this way.
pub fn enters_with_a_counter<const KIND: usize>(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[KIND] += 1;
    Ok(())
}

/// "This permanent enters with `N` [kind] counters on it" (CR 614.1c, 122.6): `KIND` is `CounterKind::X as usize`. A
/// replacement of how it enters, so a permanent entering as a copy of it has them too (CR 707.9a) and one that becomes a copy
/// of it on the battlefield does not. Divine Intervention (two intervention), Braided Net, Gemstone Mine, Icatian
/// Moneychanger, Peter Parker's Camera, Reckoner Bankbuster and Wishclaw Talisman (three), Fylgja (four healing) and Dark
/// Depths (ten ice) print it; +1/+1 counters are `enters_with_plus_one_counters`, and one counter `enters_with_a_counter`.
pub fn enters_with_counters<const KIND: usize, const N: i32>(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[KIND] += N;
    Ok(())
}

/// "Remove a [kind] counter from this permanent" as an effect, not a cost (CR 122.1): `KIND` is `CounterKind::X as usize`.
/// With none on it, or once it has left the battlefield (CR 400.7), nothing happens. Divine Intervention's and the depletion
/// lands' upkeep abilities ("At the beginning of your upkeep, remove a [kind] counter from this ..."), Dark Depths' "{3}:
/// Remove an ice counter from Dark Depths" and the ability Dread Wight gives ("{4}: Remove a paralyzation counter from this
/// creature").
pub fn remove_a_counter_from_this<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::ALL[KIND], 1);
    Ok(())
}

/// "This permanent enters with `N` +1/+1 counters on it" (CR 614.1c, 122.1). Botanical Brawler, Costume Closet (two) and
/// Triskelion (three) print it; one is `enters_with_a_counter`.
pub fn enters_with_plus_one_counters<const N: i32>(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::PlusOne as usize] += N;
    Ok(())
}

/// "This creature enters with `N` -1/-1 counters on it" (CR 614.1c). Glen Elendra Guardian, Flitterwing Nuisance (one)
/// and Moonshadow (six) print it.
pub fn enters_with_minus_one_counters<const N: i32>(_: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    entering.counters[CounterKind::MinusOne as usize] += N;
    Ok(())
}

/// "This creature enters with `N` [kind] counters on it if you cast it from your hand" (CR 614.1c, 601.2a, 109.5), `KIND` a
/// `CounterKind` as `usize`: the player it enters under the control of cast it, from their own hand
/// (`history::you_cast_it_from_your_hand`). Put onto the battlefield any other way (reanimated, flickered, cast from exile, a
/// graveyard or another player's hand, CR 400.3), it enters without them. Myojin of Cleansing Fire, Myojin of Infinite Rage and Myojin of
/// Night's Reach (one divinity counter) and Patched Plaything (two -1/-1 counters) print it.
pub fn enters_with_counters_if_cast_from_your_hand<const KIND: usize, const N: i32>(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    if crate::history::you_cast_it_from_your_hand(g, entering.object, entering.controller) {
        entering.counters[KIND] += N;
    }
    Ok(())
}

/// "Remove a -1/-1 counter from this creature" (CR 122.1): nothing from one that has left the battlefield or has none by now
/// (CR 603.4, 608.2b). Moonshadow, Encumbered Reejerey and Reluctant Dounguard print it as a triggered ability's effect.
pub fn remove_a_minus_one_counter_from_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    if crate::targets::permanent(g, source) && g.obj(source).counters(CounterKind::MinusOne) > 0 {
        g.remove_counters(source, CounterKind::MinusOne, 1);
    }
    Ok(())
}

/// "Target creature gets +`P`/+`T` until end of turn" (CR 611.2a), the creature being the ability's first target; nothing
/// if it is no longer a legal target as the spell or ability resolves (CR 608.2b). Bedeck // Bedazzle, Collective
/// Brutality, Dismember, Fervent Champion, Giant Growth, Grim Bauble, Harvester of Misery, Icy Reception, Last Gasp,
/// Locust Spray, Proft, Stab, The Mightstone and Weakstone, Theorix Charm, Umezawa's Jitte, Shambling Ghast and Shrouded Shepherd print it; Fang Guardian
/// aims it at a Vehicle too, which a +P/+T effect reaches like any permanent.
pub fn target_creature_gets<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        crate::pump(g, item.object, creature, P, T);
    }
    Ok(())
}

/// "Target creature gets +`power`/+`toughness` and gains each of `keywords` until end of turn" (CR 611.2a, 613.1f): one instruction
/// of the pump and every keyword, the creature being the ability's first target; nothing if it is no longer a legal target as the
/// spell resolves (CR 608.2b). Scales of Shale (+2/+0, lifelink and indestructible) and Rush of Vitality (+1/+0, the same two) print it.
pub fn target_creature_gets_and_gains_all(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keywords: &[Keyword]) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        instruction(g, |g| {
            crate::pump(g, item.object, creature, power, toughness);
            for keyword in keywords {
                gain_until_end_of_turn(g, item.object, creature, *keyword);
            }
        });
    }
    Ok(())
}

/// "Target creature gets +X/+0 until end of turn" (`P` 1, `T` 0) or "-X/-X" (both -1) (CR 107.3a, 611.2a): `P` and `T` times the X
/// announced for the spell or ability, whichever cost was paid; nothing if the target is no longer legal as it resolves (CR 608.2b).
/// Howl from Beyond, Slice from the Shadows, Blazing Shoal and Sickening Shoal print it, and with the X a cost chose - cards revealed from
/// a hand or exiled from a graveyard - Martyr of Spores and Painbringer; Cackling Witch pays {X}.
pub fn target_creature_gets_x_times<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        let x = i32::try_from(item.x).unwrap_or(i32::MAX);
        crate::pump(g, item.object, creature, P * x, T * x);
    }
    Ok(())
}

/// Several "Target creature gets +P/+T until end of turn" sentences, one per target word, in order (CR 115.1, 115.3, 611.2a): `sizes[i]`
/// is the change for the creature chosen for target `i`, each sentence its own instruction. The same creature may be chosen for two words,
/// and each sentence pumps it again. A target no longer legal as the spell resolves is skipped and the others still get theirs (CR 608.2b).
/// Which creatures may be targeted is the card's own. Agony Warp, Martial Glory and Mabel's Mettle (two sentences) and Bounty of Might
/// and Seeds of Strength (three) print it.
pub fn each_target_creature_gets(g: &mut dyn Game, item: &StackItem, sizes: &[(i32, i32)]) -> Result<(), Suspend> {
    for (slot, &(power, toughness)) in sizes.iter().enumerate() {
        if slot > 0 {
            g.end_sentence();
        }
        if let Some(creature) = crate::targets::object(g, item, slot) {
            crate::pump(g, item.object, creature, power, toughness);
        }
    }
    Ok(())
}

/// "[Source] deals X damage to each creature without flying and each player" (CR 107.3a, 120.3): one event for every creature
/// without flying on the battlefield and each player, the spell's X to each. Earthquake and Molten Disaster print it.
pub fn x_damage_to_each_creature_without_flying_and_each_player(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_creature_without_flying_and_each_player(g, item, item.x)
}

/// "Target creature gets -X/-X until end of turn, where X is the number of permanent cards in your graveyard" (CR 110.4a, 608.2h):
/// X is counted once, as the ability resolves, in its controller's graveyard (CR 109.5: "your"), and is a fixed amount from then on
/// (CR 611.2a). With the target illegal the core does not resolve the ability (CR 608.2b). Chupacabra Echo and Cloud of Darkness print it.
pub fn target_creature_gets_minus_x_x_for_permanent_cards_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::targets::permanent_cards_in_graveyard(g, item.controller) as i32;
    crate::pump(g, item.object, creature, -x, -x);
    Ok(())
}

/// "Target creature gets +X/+0 until end of turn, where X is the number of creature cards in your graveyard" (CR 608.2h, 611.2a): X
/// is counted once, as the spell resolves, in its controller's graveyard (CR 109.5: "your"); the spell itself is still on the stack.
/// With the target illegal the core does not resolve the spell (CR 608.2b). Ghoul's Feast and Soulshriek (before its other sentence)
/// print it.
pub fn target_creature_gets_x_power_for_creature_cards_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::creature_cards_in_graveyard(g, item.controller) as i32;
    crate::pump(g, item.object, creature, x, 0);
    Ok(())
}

/// "Target creature you control gets +X/+0 and gains first strike and trample until end of turn" (CR 611.2a, 702.7a, 702.19a): one
/// instruction, X being the value announced for the {X} of the spell's cost (CR 107.3a). With the target illegal the core does not
/// resolve the spell (CR 608.2b). Frantic Confrontation and Lunar Frenzy print it.
pub fn target_creature_gets_x_power_first_strike_and_trample(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        crate::pump(g, item.object, creature, item.x as i32, 0);
        gain_until_end_of_turn(g, item.object, creature, Keyword::FirstStrike);
        crate::trample_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

/// "[Target creature] gets +X/+X until end of turn, where X is this creature's power" (CR 611.2a, 608.2h): X is worked out once, as the
/// ability resolves, from the source's power then, or as it last was on the battlefield if it has left (CR 113.7a); a negative power
/// gives zero (CR 107.1b). With the target illegal the core does not resolve the ability (CR 608.2b). Hemosymbic Mite, Picard, Leading by
/// Example and Wildwood Mentor print it.
pub fn target_creature_gets_plus_x_x_for_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::targets::power_or_last_known(g, item.object).max(0);
    crate::pump(g, item.object, creature, x, x);
    Ok(())
}

/// "[Target creature] gets -X/-X until end of turn, where X is this creature's power" (CR 611.2a, 608.2h):
/// `target_creature_gets_plus_x_x_for_this_power`, taken away: the power it last had where it died or was sacrificed as the cost
/// (CR 113.7a), and nothing for a negative power (CR 107.1b). Raffine's Silencer and Stalactite Stalker print it.
pub fn target_creature_gets_minus_x_x_for_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::targets::power_or_last_known(g, item.object).max(0);
    crate::pump(g, item.object, creature, -x, -x);
    Ok(())
}

/// "[Target creature] gets +X/+0 until end of turn, where X is this creature's power" (CR 611.2a, 608.2h): X is worked out once, as the
/// ability resolves, from the source's power then, or as it last was on the battlefield if it has left (CR 113.7a); a negative power
/// gives zero (CR 107.1b). With the target illegal the core does not resolve the ability (CR 608.2b). Brambleguard Captain and Gruul
/// Beastmaster print it.
pub fn target_creature_gets_plus_x_plus_0_for_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::targets::power_or_last_known(g, item.object).max(0);
    crate::pump(g, item.object, creature, x, 0);
    Ok(())
}

/// "This creature gets +X/+X until end of turn, where X is its power" (CR 611.2a, 608.2h): X is the power this creature has as the
/// ability resolves, or as it last was on the battlefield if it has left (CR 113.7a); a negative power gives zero (CR 107.1b). The
/// pump is on this creature itself, so it does nothing once the creature has left the battlefield (CR 400.7). Yew Spirit and
/// Chameleon Colossus print it.
pub fn this_gets_plus_x_x_for_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = crate::targets::power_or_last_known(g, item.object).max(0);
    crate::pump(g, item.object, item.object, x, x);
    Ok(())
}

/// "This creature gets +X/+0 until end of turn, where X is the sacrificed creature's power" or "the power of the creature tapped this
/// way" (CR 608.2h, 611.2a): X is read once, as the ability resolves, from the one creature its cost sacrificed or tapped
/// (`Query::cost_objects`): the power it has then, or the power it last had on the battlefield once it has left; a negative power
/// gives zero (CR 107.1b). The pump is on the ability's own source, so it does nothing once that has left the battlefield (CR 400.7).
/// Dina, Soul Steeper and Impelled Giant print it.
pub fn this_gets_plus_x_plus_0_for_the_cost_creatures_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(&creature) = g.cost_objects(item).first() else { return Ok(()) };
    let x = crate::targets::power_or_last_known(g, creature).max(0);
    crate::pump(g, item.object, item.object, x, 0);
    Ok(())
}

/// "This creature gets +X/+0 until end of turn, where X is the number of artifacts you control" (CR 608.2h, 611.2a): X is counted once,
/// as the ability resolves, the creature itself included when it is an artifact. It does nothing once the creature has left the
/// battlefield (CR 400.7). Hellkite Igniter and Aerid Konstrari (after it creates a Heartwood token) print it.
pub fn this_gets_plus_x_plus_0_for_artifacts_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = crate::artifacts_you_control(g, item.controller) as i32;
    crate::pump(g, item.object, item.object, x, 0);
    Ok(())
}

/// "This creature gets +X/+0 until end of turn, where X is the greatest mana value among artifacts you control" (CR 202.3, 608.2h,
/// 611.2a): X is the greatest mana value of an artifact you control, 0 with none, counted once as the ability resolves. An artifact
/// creature counts itself. It does nothing once the creature has left the battlefield (CR 400.7). Pyreswipe Hawk and Edgar, Master
/// Machinist print it.
pub fn this_gets_plus_x_plus_0_for_greatest_artifact_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Artifact))
        .map(|id| g.mana_value(id) as i32)
        .max()
        .unwrap_or(0);
    crate::pump(g, item.object, item.object, x, 0);
    Ok(())
}

/// "Target creature gets +X/+X until end of turn, where X is the number of creatures you control" (CR 608.2h, 611.2a): X is counted
/// once, as the spell or ability resolves; with the target illegal nothing happens (CR 608.2b). Elder of Laurels, Frontline Rush
/// and King Harald's Revenge print it.
pub fn target_creature_gets_plus_x_x_for_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::creatures_you_control(g, item.controller) as i32;
    crate::pump(g, item.object, creature, x, x);
    Ok(())
}

/// "Target creature gets +X/+X until end of turn, where X is the number of lands you control" (CR 608.2h, 611.2a): X is counted
/// once, as the spell or ability resolves; with the target illegal nothing happens (CR 608.2b). Strength of Cedars and Rubblehulk's
/// bloodrush ability print it.
pub fn target_creature_gets_plus_x_x_for_lands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::lands_you_control(g, item.controller) as i32;
    crate::pump(g, item.object, creature, x, x);
    Ok(())
}

/// "Until end of turn, target creature gains trample and gets +X/+X, where X is the number of lands you control" (CR 611.2c, 608.2h):
/// X is the lands the ability's controller controls as it resolves, counted once, not again as the lands change; nothing happens
/// if the first target is no longer legal (CR 608.2b). Summon: Titan and Jiang Yanggu print it.
pub fn first_target_gains_trample_and_grows_by_your_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::lands_you_control(g, item.controller) as i32;
    instruction(g, |g| {
        crate::trample_until_end_of_turn(g, item.object, creature);
        crate::pump(g, item.object, creature, x, x);
    });
    Ok(())
}

/// "Until end of turn, target creature gets +`P`/+`T` and gains 'When this creature dies, …'" (CR 611.2a, 613.1f): both are continuous
/// effects of the resolving spell or ability on its first target, one instruction (CR 608.2b: nothing if it is no longer a legal
/// target), the granted ability being the card's delayed ability `N`. Fake Your Own Death, Perigee Beckoner and Presumed Dead print it.
pub fn target_creature_gets_and_gains_dies_trigger<const P: i32, const T: i32, const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.one_instruction(&mut |g| {
        crate::pump(g, item.object, creature, P, T);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, N)), Duration::EndOfTurn);
        Ok(())
    })
}

/// "Target creature gets -1/-1 until end of turn. That creature gets -13/-13 until end of turn instead if a creature died this turn" (CR
/// 608.2c, 611.2a, 700.4): `P`/`T`, or `MP`/`MT` if any creature died this turn, a token's or an opponent's death included. The death is
/// looked at as the spell or ability resolves, and the first target gets the one modifier or the other, never both; nothing if it is no
/// longer a legal target (CR 608.2b). Tragic Banshee and Tragic Slip print it.
pub fn target_creature_gets_instead_if_a_creature_died<const P: i32, const T: i32, const MP: i32, const MT: i32>(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    if crate::history::creatures_died_this_turn(g, None) > 0 { target_creature_gets::<MP, MT>(g, item) } else { target_creature_gets::<P, T>(g, item) }
}

/// "Target creature blocks this turn if able" (CR 509.1c, 611.2a): the creature, the ability's first target, must block if it can until the
/// turn ends; nothing if it is no longer a legal target as the spell or ability resolves (CR 608.2b). Academic Dispute (before its other
/// sentences) and Culvert Ambusher print it.
pub fn target_creature_blocks_this_turn_if_able(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::MustBlock, Duration::EndOfTurn);
    }
    Ok(())
}

/// "`creature` blocks this creature this turn if able" (CR 509.1c, 611.2a): `creature` must block the creature `source` names, as
/// far as the restrictions allow, until the turn ends (`EffectKind::MustBlockAttacker`, whose attacker is `source`). The creature is
/// not named by a target here: the caller chose it, or a defending player did. Torchling, Matsu-Tribe Decoy, Rampant Elephant,
/// Trumpeting Armodon, Sisters of Stone Death, Auriok Siege Sled and Crashing Boars print the sentence.
pub fn block_this_creature_this_turn_if_able(g: &mut dyn Game, source: ObjectId, creature: ObjectId) {
    g.add_effect(source, creature, EffectKind::MustBlockAttacker(source), Duration::EndOfTurn);
}

/// "Target creature blocks this creature this turn if able" (CR 509.1c, 611.2a): the first target must block the ability's source
/// until the turn ends; nothing if it is no longer a legal target as the ability resolves (CR 608.2b). Torchling, Matsu-Tribe Decoy,
/// Rampant Elephant, Trumpeting Armodon, Sisters of Stone Death, Burning-Tree Bloodscale, Tangle Angler and, of an artifact creature,
/// Auriok Siege Sled print it.
pub fn target_creature_blocks_this_creature_this_turn_if_able(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        block_this_creature_this_turn_if_able(g, item.object, creature);
    }
    Ok(())
}

/// "Target creature blocks this creature this combat if able" (CR 509.1c, 611.2b): the first target must block the attacking creature
/// the ability's source is, for this combat only (`EffectKind::MustBlockAttacker`, `Duration::EndOfCombat`); nothing if the target is no
/// longer legal (CR 608.2b). Impetuous Devils' attack trigger and Avalanche Tusker's print it.
pub fn target_creature_blocks_this_attacker_this_combat_if_able(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::MustBlockAttacker(item.object), Duration::EndOfCombat);
    }
    Ok(())
}

/// "Target creature doesn't untap during its controller's next untap step" (CR 502.3, 611.2a): the first target stays tapped through the
/// next untap step of whoever controls it when that step comes, not of the player who controls it as this resolves. Barl's Cage and
/// Fogwalker print it.
pub fn target_doesnt_untap_during_its_controllers_next_untap_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

/// "Tap that creature and it doesn't untap during its controller's next untap step" (CR 701.26a, 502.3, 611.2a): the creature the
/// trigger is about, if it is still on the battlefield (CR 400.7), tapped and held through the next untap step of whoever controls it
/// then; one already tapped is held too. Frostwalk Bastion, Matsu-Tribe Sniper, Kashi-Tribe Warriors, Orochi Ranger, Kashi-Tribe
/// Reaver, Matsu-Tribe Birdstalker and Matsu-Tribe Decoy print it. Queen of Ice and Mercurial Kite say it in two sentences, which do
/// the same: the tap is an event of its own, and the second sentence is one more change.
pub fn tap_that_creature_and_it_doesnt_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if crate::targets::permanent(g, creature) {
        g.tap(creature);
        g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

/// "Target creature gets +`P`/+`T` until end of turn. You gain `LIFE` life" (CR 611.2a, 119.3, 608.2b): both are lost if the target is no
/// longer legal as the spell resolves, since a spell with only illegal targets does not resolve. Which creatures may be targeted is the
/// card's own. Moment of Triumph (+2/+2, 2 life), Syphon Fuel (-6/-6, 2) and Locthwain Scorn (-3/-3, 2) print it.
pub fn target_creature_gets_and_you_gain_life<const P: i32, const T: i32, const LIFE: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets::<P, T>(g, item)?;
    g.end_sentence();
    gain_life(g, item, LIFE)
}

/// "Target creature gets +`P`/+`T` until end of turn. Draw a card." (CR 611.2a, 121.1): two sentences, the creature being the spell's first
/// target; if it is no longer a legal target as the spell resolves, the spell does not resolve and nothing, the draw included, happens (CR 608.2b).
/// Killian's Confidence (+1/+1), Fleeting Distraction (-1/-0), Rebellious Strike and Sugar Rush (+3/+0) and Gallantry (+4/+4) print it.
pub fn target_creature_gets_then_draw_a_card<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets::<P, T>(g, item)?;
    g.end_sentence();
    draw(g, item, 1)
}

/// "Target creature gets +`power`/+`toughness` and gains `keyword` until end of turn. Draw a card." (CR 611.2a, 121.1): two sentences,
/// the creature being the ability's first target; if it is no longer a legal target as the ability resolves, the ability does not
/// resolve and nothing, the draw included, happens (CR 608.2b). Basilica Skullbomb (+2/+2, flying) and Maze Skullbomb (+3/+3,
/// trample) print it.
pub fn target_creature_gets_and_gains_then_draw_a_card(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keyword: Keyword) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, power, toughness, keyword)?;
    g.end_sentence();
    draw(g, item, 1)
}

/// "Target creature gets +`P`/+`T` until end of turn. Proliferate." (CR 611.2a, 701.34a): two sentences, the creature being the spell's
/// first target; if it is no longer a legal target as the spell resolves, the spell does not resolve and nothing, the proliferate
/// included, happens (CR 608.2b). Drown in Ichor (-4/-4) and Whisper of the Dross (-1/-1) print it.
pub fn target_creature_gets_then_proliferate<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets::<P, T>(g, item)?;
    g.end_sentence();
    proliferate(g, item)
}

/// "Target creature gets +`P`/+`T` until end of turn. Scry `N`." (CR 611.2a, 701.22a): two sentences, the creature being the spell's first
/// target; if it is no longer a legal target as the spell resolves, the spell does not resolve and nothing, the scry included, happens
/// (CR 608.2b). Battlewise Valor (+2/+2, scry 1), Ferocious Charge (+4/+4, scry 2) and Lose Hope (-1/-1, scry 2) print it.
pub fn target_creature_gets_then_scry<const P: i32, const T: i32, const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets::<P, T>(g, item)?;
    g.end_sentence();
    scry(g, item, N)
}

/// "Target creature gets +`power`/+`toughness` and gains `keyword` until end of turn. Scry `n`." (CR 611.2a, 701.22a): two sentences,
/// the creature being the spell's first target; if it is no longer a legal target as the spell resolves, the spell does not resolve and
/// nothing, the scry included, happens (CR 608.2b). Storm Strike, Kindled Heroism, Daring Escape and Coming In Hot (+1/+0, first strike),
/// Furious Bellow (+3/+0, first strike) and Hamato Guardian Stance (+1/+3, flying) print it, each with scry 1.
pub fn target_creature_gets_and_gains_then_scry(
    g: &mut dyn Game,
    item: &StackItem,
    power: i32,
    toughness: i32,
    keyword: Keyword,
    n: usize,
) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, power, toughness, keyword)?;
    g.end_sentence();
    scry(g, item, n)
}

/// "Target creature gets +`P`/+`T` and gains `keyword` until end of turn" (CR 611.2a): one instruction of two continuous effects,
/// the creature being the ability's first target; nothing if it is no longer a legal target as the spell or ability resolves
/// (CR 608.2b). The body of the `target_creature_gets_and_gains_*` effects, and Streambed Aquitects' whose landwalk is read through
/// its words.
pub fn target_creature_gets_and_gains(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keyword: Keyword) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        instruction(g, |g| {
            crate::pump(g, item.object, creature, power, toughness);
            gain_until_end_of_turn(g, item.object, creature, keyword);
        });
    }
    Ok(())
}

/// "Target creature gets +`P`/+`T` and gains first strike until end of turn" (CR 611.2a, 702.7): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Interjection
/// (+2/+2), Molecular Modifier (+1/+0), Charge the Sanctum's single-target mode (+2/+0) and Riverguard's Reflexes (+2/+2) print it.
pub fn target_creature_gets_and_gains_first_strike<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::FirstStrike)
}

/// "Target creature gets +`P`/+`T` and gains deathtouch until end of turn" (CR 611.2a, 702.2): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell or ability resolves (CR 608.2b).
/// Rampart Hunter (+2/+2), Scathing Shadelock's prepare spell (+2/+0) and Haunted Hellride (+1/+0) print it.
pub fn target_creature_gets_and_gains_deathtouch<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Deathtouch)
}

/// "Target creature gets +`P`/+`T` and gains flying until end of turn" (CR 611.2a, 702.9): one instruction, the creature being the
/// ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Hamato Guardian Stance
/// (+1/+3, then scry 1) and Acrobatic Leap (+1/+3, then untap it) print it, each followed by a sentence of its own.
pub fn target_creature_gets_and_gains_flying<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Flying)
}

/// "Target creature gets +`P`/+`T` and gains vigilance until end of turn" (CR 611.2a, 702.20): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell or ability resolves (CR 608.2b).
/// Q Continuum's mode and Surly Farrier's ability (+1/+1) and Might of the Ancestors (+2/+0) print it.
pub fn target_creature_gets_and_gains_vigilance<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Vigilance)
}

/// "Target creature gets +`P`/+`T` and gains indestructible until end of turn" (CR 611.2a, 702.12b): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell or ability resolves (CR 608.2b).
/// Dark Endurance (+2/+0), Masterful Flourish, Reigning Victor and Foot Elite (+1/+0) print it, and Adamant Will (+2/+2).
pub fn target_creature_gets_and_gains_indestructible<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Indestructible)
}

/// "Target creature explores" (CR 701.44a): the creature being the ability's first target; nothing if it is no longer a legal
/// target as the ability resolves (CR 608.2b). The Map token, Lodestone Needle's back face and Miner's Guidewing print it.
pub fn target_creature_explores(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        crate::explore(g, creature)?;
    }
    Ok(())
}

/// "It explores" or "that creature explores" of the creature a trigger is about (CR 701.44a), "whenever a creature you control
/// enters" for one: it explores even if it has left the battlefield by then (CR 701.44c). Path of Discovery and Captain Kathryn
/// Janeway print it.
pub fn subject_explores(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        crate::explore(g, creature)?;
    }
    Ok(())
}

/// "Target creature gets +`P`/+`T` and gains haste until end of turn" (CR 611.2a, 702.10): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Wild Ride
/// (+3/+0), Fame (+2/+0) and Kavaron Turbodrone (+1/+1) print it.
pub fn target_creature_gets_and_gains_haste<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        instruction(g, |g| {
            crate::pump(g, item.object, creature, P, T);
            crate::haste_until_end_of_turn(g, item.object, creature);
        });
    }
    Ok(())
}

/// "Target creature gets +`P`/+`T` and gains trample until end of turn" (CR 611.2a, 702.19): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Blitzball
/// Shot (+3/+3), Fanatical Fever (+3/+0), Fanatical Strength (+3/+3) and Run Amok (+3/+3) print it.
pub fn target_creature_gets_and_gains_trample<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Trample)
}

/// "Target creature gets +`P`/+`T` until end of turn and must be blocked this turn if able" (CR 611.2a, 509.1c): one instruction, the
/// pump and the requirement as a lasting rule on that creature for this turn; nothing if it is no longer a legal target as the spell resolves
/// (CR 608.2b), and then the requirement is not added. Compelled Duel (+3/+3) and Emergent Growth (+5/+5) print it.
pub fn target_creature_gets_and_must_be_blocked<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        crate::pump(g, item.object, creature, P, T);
        g.add_lasting_rule(item, 0, Target::Object(creature), Duration::EndOfTurn);
    });
    Ok(())
}

/// "Target creature gets +`P`/+`T` and gains hexproof until end of turn" (CR 611.2a, 702.11b): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Blossoming
/// Defense (+2/+2), Chase Inspiration (+0/+3), Dive Down (+0/+3) and Patriot Shield Wielder's ability (+2/+0) print it.
pub fn target_creature_gets_and_gains_hexproof<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Hexproof)
}

/// "Target creature gets +`P`/+`T` and gains lifelink until end of turn" (CR 611.2a, 702.15): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell or ability resolves (CR 608.2b).
/// Give In to Violence (+2/+2) and Reverent Howl's second mode (+2/+2) print it.
pub fn target_creature_gets_and_gains_lifelink<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Lifelink)
}

/// "Target creature gets +`P`/+`T` and gains reach until end of turn" (CR 611.2a, 702.17): one instruction, the creature being the
/// ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Gift of Strength (+3/+3),
/// Shape the Sands (+0/+5), Silk Net and Snare the Skies (+1/+1) print it.
pub fn target_creature_gets_and_gains_reach<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::Reach)
}

/// "Target creature gets +`P`/+`T` and gains double strike until end of turn" (CR 611.2a, 702.4): one instruction, the creature
/// being the ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Sangrite Surge
/// (+3/+3) and Uncaged Fury (+1/+1) print it.
pub fn target_creature_gets_and_gains_double_strike<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_gets_and_gains(g, item, P, T, Keyword::DoubleStrike)
}

/// "One or two target creatures each get +`P`/+`T` until end of turn" (CR 611.2a): every target still legal as the spell
/// resolves (CR 608.2b), pumped as one instruction. Appeal to Eirdu (+2/+1), Opera Love Song's mode (+2/+0) and Spiritcall
/// Enthusiast's Scrollboost (+2/+2) print it.
pub fn targets_get<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = crate::targets::legal_objects(g, item);
    instruction(g, |g| {
        for creature in creatures {
            crate::pump(g, item.object, creature, P, T);
        }
    });
    Ok(())
}

/// "One or two target creatures each get +`P`/+`T` and gain `keyword` until end of turn" (CR 611.2a): every target still legal
/// as the ability resolves (CR 608.2b), pumped and given the keyword as one instruction, the two a card would otherwise write
/// as two steps. Heroes' Hangout's Patrol Night (+1/+0 and first strike), Invigorated Rampage's second mode (+2/+0 and trample)
/// and Vic Fontaine, One Night Only (+2/+0 and lifelink) print it.
pub fn targets_get_and_gain(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keyword: Keyword) -> Result<(), Suspend> {
    targets_get_and_gain_keywords(g, item, power, toughness, &[keyword])
}

/// "Up to two target creatures each get +`power`/+`toughness` and gain [several keywords] until end of turn" (CR 611.2a): every
/// target still legal as the spell or ability resolves (CR 608.2b), pumped and given each keyword as one instruction;
/// `targets_get_and_gain` is the form with one keyword. Invasion of Kylem (+2/+0, vigilance and haste) and Desperate Stand (+2/+0, first strike
/// and vigilance) print it; so do, of a single "Target creature gets ... and gains A and B", Rush of Vitality and Scales of Shale (lifelink
/// and indestructible), Aerial Maneuver and Daring Leap (flying and first strike), Rig for War and Smaug's Fury (reach and first strike) and
/// Purging Stormbrood's Absorb Essence (lifelink and hexproof).
pub fn targets_get_and_gain_keywords(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keywords: &[Keyword]) -> Result<(), Suspend> {
    let creatures = crate::targets::legal_objects(g, item);
    instruction(g, |g| {
        for creature in creatures {
            crate::pump(g, item.object, creature, power, toughness);
            for &keyword in keywords {
                gain_until_end_of_turn(g, item.object, creature, keyword);
            }
        }
    });
    Ok(())
}

/// "One or two target creatures each gain `keyword` until end of turn" (CR 611.2a): every target still legal as the ability
/// resolves (CR 608.2b), granted as one instruction, as `targets_get` pumps its targets. K't'inga-Class Battle Cruiser (flying), Shuttlecraft Galileo (flying) and Swashbuckler
/// Extraordinaire (double strike) print it.
pub fn targets_gain(g: &mut dyn Game, item: &StackItem, keyword: Keyword) -> Result<(), Suspend> {
    let creatures = crate::targets::legal_objects(g, item);
    instruction(g, |g| {
        for creature in creatures {
            gain_until_end_of_turn(g, item.object, creature, keyword);
        }
    });
    Ok(())
}

/// Which of `objects` the move `instruction` makes moved, wherever each ended up: what "that many", "as many" and a "returned this
/// way" that names no zone count. One sent elsewhere instead - a commander put into the command zone (CR 903.9b), a permanent exiled
/// by another effect - counts: the rulings of Settle the Wreckage (2026-06-29), Glimpse of Tomorrow (2021-06-18), Flood of Tears
/// (2019-07-12) and Warp World (2019-05-03). One that had left before (CR 400.7) or can't be moved (phased out, CR 702.26b) does not.
/// By their ids before the move, so a merged permanent is one however many cards it became (CR 731.2). Text that names the zone ("put
/// into your hand this way") counts what arrived there, which `return_to_hand` and `put_into_library` answer with; "if you do" asks
/// neither (CR 118.12). Winds of Change asks it of cards, Faerie Slumber Party of permanents.
pub fn moved_this_way(g: &mut dyn Game, objects: &[ObjectId], instruction: impl FnOnce(&mut dyn Game)) -> Vec<ObjectId> {
    let there: Vec<ObjectId> = objects.iter().copied().filter(|&id| cantrip_api::is_live(g, id)).collect();
    instruction(g);
    there.into_iter().filter(|&id| g.obj(id).became.is_some()).collect()
}

/// The permanents of `left` that a move of their own put into a graveyard - for creatures, "died this way" (CR 700.4) - by
/// their ids on the battlefield (their last-known information, CR 608.2h): one that regenerated, was indestructible or went
/// elsewhere instead did not, and a merged permanent counts once however many cards it became (CR 731.2, 731.3c). Hellfire
/// and Glyph of Reincarnation ("creatures that died this way") and Volcanic Eruption ("Mountains put into a graveyard this
/// way") read it.
pub fn put_into_a_graveyard(q: &dyn Query, left: &LeftBattlefield) -> Vec<ObjectId> {
    left.permanents()
        .iter()
        .copied()
        .filter(|&old| q.obj(old).became.is_some_and(|new| q.obj(new).zone.is(ZoneKind::Graveyard)))
        .collect()
}

/// "Destroy all nonland permanents with mana value `limit` or less" (CR 701.8a): every such permanent on the battlefield,
/// destroyed at once. The permanents it destroyed, for what the rest of the text does with them. Culling Ritual (2) and
/// Pest Control (1) print it.
pub fn destroy_nonland_permanents_with_mana_value_at_most(g: &mut dyn Game, limit: u32) -> LeftBattlefield {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| !g.chars(id).is(CardType::Land) && g.mana_value(id) <= limit)
        .collect();
    g.destroy_all(&doomed)
}

/// "Creatures you control gain flying until end of turn if a creature you control has flying. The same is true for
/// first strike, double strike, ..." (CR 611.2a, 613.1f, 702): each ability in `keywords` that at least one creature its
/// controller controls has as the ability resolves is granted to every creature that controller controls until end of
/// turn. The list is the card's (Concerted Effort's, Odric, Lunarch Marshal's hexproof, indestructible, lifelink...);
/// what a card's list holds beyond keywords, such as protection, is that card's own to hand out. A variant of a listed ability one of
/// them has is gained as that variant (`keywords_they_have`).
pub fn creatures_you_control_gain_keywords_they_have(g: &mut dyn Game, item: &StackItem, keywords: &[Keyword]) {
    let found = crate::keywords_they_have::of_creatures_controlled_by(g, item.controller, Keywords::of(keywords));
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            crate::keywords_they_have::gain_until_end_of_turn(g, item.object, id, found);
        }
    });
}

/// "Destroy all creatures with mana value `min` or more and `max` or less" (CR 701.8a, 202.3): every creature on the
/// battlefield whose mana value is in the range, destroyed at once (CR 101.4). A card in play with {X} in its cost has the
/// X it was cast with (CR 202.3e), which `Query::mana_value` reads. The mana-value-bounded destruction both halves of
/// Austere Command use; the two wrappers below name each half.
pub fn destroy_creatures_with_mana_value_between(g: &mut dyn Game, min: u32, max: u32) -> LeftBattlefield {
    let doomed = creatures_with_mana_value_between(g, min, max);
    g.destroy_all(&doomed)
}

/// The creatures on the battlefield with mana value `min` or more and `max` or less (CR 202.3), for an effect that does to them what
/// `destroy_creatures_with_mana_value_between` doesn't: Wave of Terror's "they can't be regenerated".
pub fn creatures_with_mana_value_between(q: &dyn Query, min: u32, max: u32) -> Vec<ObjectId> {
    let battlefield = q.state().battlefield().iter().copied();
    battlefield.filter(|&id| q.chars(id).is(CardType::Creature) && (min..=max).contains(&q.mana_value(id))).collect()
}

/// "Destroy all creatures with mana value `N` or less" (CR 701.8a): `destroy_creatures_with_mana_value_between` from 0.
/// Austere Command's third mode and Ritual of Soot (3) print it.
pub fn destroy_creatures_with_mana_value_at_most<const N: u32>(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    destroy_creatures_with_mana_value_between(g, 0, N);
    Ok(())
}

/// "Destroy all creatures with mana value `N` or greater" (CR 701.8a): `destroy_creatures_with_mana_value_between` with no
/// upper bound. Austere Command's fourth mode prints it.
pub fn destroy_creatures_with_mana_value_at_least<const N: u32>(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    destroy_creatures_with_mana_value_between(g, N, u32::MAX);
    Ok(())
}

/// "Destroy all artifacts with mana value `limit` or less" (CR 701.8a): every such artifact on the battlefield, destroyed at
/// once. The artifacts it destroyed. Brotherhood's End (3), Hammer Mage (X) and Meltdown (X) print it.
pub fn destroy_artifacts_with_mana_value_at_most(g: &mut dyn Game, limit: u32) -> LeftBattlefield {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Artifact) && g.mana_value(id) <= limit)
        .collect();
    g.destroy_all(&doomed)
}

/// "Creatures you control get +`power`/+`toughness` until end of turn" (CR 611.2, 611.2c): the creatures `item`'s controller
/// controls as it resolves, and no creature that enters later. The creatures, for what the rest of the sentence does to them
/// ("and gain haste", "untap those creatures"). Assault Formation, Eagles of the North, Fatehold Charm, Haze of Rage, Jeskai
/// Ascendancy, Lorehold Charm, Silk Web Weaver and Warhost's Frenzy print it.
pub fn pump_creatures_you_control(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) -> Vec<ObjectId> {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &id in &creatures {
            crate::pump(g, item.object, id, power, toughness);
        }
    });
    creatures
}

/// "Creatures you control get +`P`/+`T` until end of turn" as a spell's or ability's whole effect: `pump_creatures_you_control`
/// (CR 611.2, 611.2c). Assault Formation, Castle Embereth, Dwarven Provisioner, Fatehold Charm, Haze of Rage, Master of
/// Barbs, Prudent Fateseer, Shatterwing Pegasus, Shefet Dunes, Steeling Stance, Thorin's Last Stand and Winter, Team Player print it.
pub fn creatures_you_control_get<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_creatures_you_control(g, item, P, T);
    Ok(())
}

/// "Creatures you control get +`P`/+`T` until end of turn. Untap them" (CR 611.2c, 701.26b): `pump_creatures_you_control`, then the
/// same creatures untap at one time (CR 603.2c). Jeskai Ascendancy ("Untap those creatures"), Rally to Battle (+1/+3) and Rallying
/// Roar (+1/+1) print it.
pub fn creatures_you_control_get_and_untap<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = pump_creatures_you_control(g, item, P, T);
    g.end_sentence();
    g.untap_together(&creatures);
    Ok(())
}

/// "Creatures target player controls get +`P`/+`T` until end of turn" (CR 611.2, 611.2c): the creatures the player at target
/// slot `TARGET` controls as it resolves, and no creature that enters later; nothing if that player is no longer a legal target
/// (CR 608.2b). Gnashing of Teeth (-1/-1) and How to Start a Riot (+2/+0) print it.
pub fn creatures_target_player_controls_get<const TARGET: usize, const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, TARGET) else { return Ok(()) };
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            crate::pump(g, item.object, id, P, T);
        }
    });
    Ok(())
}

/// "Creatures you control get +`P`/+`T` and gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): the creatures `item`'s
/// controller controls as it resolves, and no creature that enters later. `KEYWORDS` is a `Keywords` as `u128`
/// (`Keywords::of(&[Keyword::Vigilance]).0`). Silk, Web Weaver (+2/+2) and The Super Hero Civil War (+1/+1) print it with
/// vigilance, Catharsis (+1/+1), Ajani Unrelenting and Zariel, Archduke of Avernus (+1/+0) with haste, Hakoda, Selfless Commander
/// (+0/+5) and Make a Stand (+1/+0) with indestructible.
pub fn creatures_you_control_get_and_gain<const P: i32, const T: i32, const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for id in pump_creatures_you_control(g, item, P, T) {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Other creatures you control get +`power`/+`toughness` until end of turn" (CR 611.2, 611.2c): the creatures `item`'s
/// controller controls as it resolves but its source, and no creature that enters later. The creatures, for what the rest
/// of the sentence does to them ("and gain trample"). Restless Prairie and Summon: Esper Maduin print it.
pub fn pump_other_creatures_you_control(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) -> Vec<ObjectId> {
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for &id in &others {
            crate::pump(g, item.object, id, power, toughness);
        }
    });
    others
}

/// "Other creatures you control get +`power`/+`toughness` and gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): one
/// instruction on the creatures `item`'s controller controls as it resolves but its source, and no creature that enters later.
/// Esper Origins' chapter III (trample) and Pyrewood Gearhulk (vigilance and menace) print it.
pub fn pump_other_creatures_you_control_and_gain(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keywords: &[Keyword]) {
    instruction(g, |g| {
        for creature in pump_other_creatures_you_control(g, item, power, toughness) {
            g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(keywords)), Duration::EndOfTurn);
        }
    });
}

/// "Other creatures you control get +`P`/+`T` until end of turn" as a triggered ability's or chapter's whole effect:
/// `pump_other_creatures_you_control` (CR 611.2, 611.2c). Restless Prairie, Summon: Choco/Mog and Syr Alin print it.
pub fn other_creatures_you_control_get<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_other_creatures_you_control(g, item, P, T);
    Ok(())
}

/// "Creatures you control gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): the creatures `item`'s controller controls
/// as it resolves, and no creature that enters later. Bitter Reunion and Ingris Stingerquill print it with haste, Deafening
/// Clarion with lifelink, Spectacular Spider-Man and Invasion of Gobakhan with hexproof and indestructible, and The Wind
/// Crystal with flying and lifelink.
pub fn creatures_you_control_gain(g: &mut dyn Game, item: &StackItem, keywords: &[Keyword]) {
    creatures_you_control_where_gain(g, item, keywords, |_, _| true);
}

/// "Creatures you control [that `wanted`] gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): `creatures_you_control_gain`
/// for the creatures `wanted` accepts as `item` resolves, no creature that enters later (or comes to qualify) gaining anything.
/// Synchronized Charge's "creatures you control with counters on them gain vigilance and trample" prints it.
pub fn creatures_you_control_where_gain(g: &mut dyn Game, item: &StackItem, keywords: &[Keyword], wanted: impl Fn(&dyn Game, ObjectId) -> bool) {
    permanents_you_control_where_gain(g, item, keywords, |g, id| g.chars(id).is(CardType::Creature) && wanted(g, id));
}

/// "Creatures you control [that `wanted`] gain protection from [colors] until end of turn" (CR 611.2c, 702.16a): one instruction on the
/// creatures `item`'s controller controls and `wanted` accepts as `item` resolves, no creature that enters later gaining it. Aven
/// Warcraft and Borg Incursion (its artifact creatures) print it with a chosen color, Teroh's Vanguard with black.
pub fn creatures_you_control_where_gain_protection(g: &mut dyn Game, item: &StackItem, colors: ColorSet, wanted: impl Fn(&dyn Game, ObjectId) -> bool) {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && wanted(&*g, id)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::Protection(colors), Duration::EndOfTurn);
        }
    });
}

/// "Permanents you control [that `wanted`] gain [keywords] until end of turn" (CR 109.2, 611.2c, 702): the permanents of any
/// type `wanted` accepts as `item` resolves, none that enters or comes to qualify later gaining anything. Basri, Tomorrow's
/// Champion's "Cats you control" (a Kindred Artifact with changeling is one) and Synchronized Charge's creatures print it.
pub fn permanents_you_control_where_gain(g: &mut dyn Game, item: &StackItem, keywords: &[Keyword], wanted: impl Fn(&dyn Game, ObjectId) -> bool) {
    permanents_you_control_where_gain_set(g, item, Keywords::of(keywords), wanted);
}

fn permanents_you_control_where_gain_set(g: &mut dyn Game, item: &StackItem, keywords: Keywords, wanted: impl Fn(&dyn Game, ObjectId) -> bool) {
    let permanents: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| wanted(&*g, id)).collect();
    instruction(g, |g| {
        for id in permanents {
            g.add_effect(item.object, id, EffectKind::AddKeywords(keywords), Duration::EndOfTurn);
        }
    });
}

/// "Creatures you control gain [keywords] until end of turn" as the whole effect of an ability or spell (CR 611.2, 611.2c,
/// 702): `creatures_you_control_gain` with the keywords printed, `KEYWORDS` a `Keywords` as `u128`
/// (`Keywords::of(&[Keyword::Haste]).0`). Bitter Reunion (haste), Deafening Clarion and Indelicate Healer (lifelink), Summon:
/// Fat Chocobo (trample) and Terror of Mount Velus (double strike) print it.
pub fn creatures_you_control_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    permanents_you_control_where_gain_set(g, item, Keywords(KEYWORDS), |g, id| g.chars(id).is(CardType::Creature));
    Ok(())
}

/// "Permanents you control gain [keywords] until end of turn" (CR 109.2, 611.2c, 702): `creatures_you_control_gain_until_end_of_turn`
/// for the permanents of every type `item`'s controller controls as it resolves, and none that enters later. Boros Charm, Ultimate
/// Magic: Holy and Soul of New Phyrexia (indestructible), Heroic Intervention and Restoration Magic (hexproof and indestructible)
/// print it.
pub fn permanents_you_control_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    permanents_you_control_where_gain_set(g, item, Keywords(KEYWORDS), |_, _| true);
    Ok(())
}

/// "All creatures gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): every creature on the battlefield as it resolves,
/// whoever controls it, and none that enters later. Kenrith, the Returned King (trample and haste) and Towering Titan (trample)
/// print it.
pub fn all_creatures_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_on_the_battlefield(&*g);
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "[Those] creatures lose [keywords] until end of turn" (CR 611.2a, 611.2c, 613.1f): every creature on the battlefield as it
/// resolves, whoever controls it, that `which` says yes to, all in one instruction, and none that enters later. Whiteout (all
/// creatures) and Thundercloud Elemental (all other creatures) print it for flying.
pub fn creatures_where_lose_until_end_of_turn(g: &mut dyn Game, item: &StackItem, lost: Keywords, which: impl Fn(ObjectId) -> bool) {
    let creatures = creatures_on_the_battlefield(&*g);
    instruction(g, |g| {
        for id in creatures.into_iter().filter(|&id| which(id)) {
            g.add_effect(item.object, id, EffectKind::LoseKeywords(lost), Duration::EndOfTurn);
        }
    });
}

/// "Other creatures you control gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): `creatures_you_control_gain` for the
/// creatures `item`'s controller controls but its source, and no creature that enters later. Blood-Sport Champion's "if it was
/// kicked, other creatures you control gain deathtouch until end of turn" prints it.
pub fn other_creatures_you_control_gain(g: &mut dyn Game, item: &StackItem, keywords: &[Keyword]) {
    let source = item.object;
    creatures_you_control_where_gain(g, item, keywords, move |_, id| id != source);
}

/// "Other creatures you control gain [keywords] until end of turn" as the whole effect of an ability (CR 611.2, 611.2c, 702):
/// `other_creatures_you_control_gain` with the keywords printed, `KEYWORDS` a `Keywords` as `u128`
/// (`Keywords::of(&[Keyword::Deathtouch]).0`). Blood-Sport Champion (deathtouch) and Goring Ceratops (double strike) print it.
pub fn other_creatures_you_control_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    permanents_you_control_where_gain_set(g, item, Keywords(KEYWORDS), |g, id| id != source && g.chars(id).is(CardType::Creature));
    Ok(())
}

/// "All creatures get +`power`/+`toughness` until end of turn" (CR 611.2, 611.2c): every creature on the battlefield as
/// `source`'s spell or ability resolves, whoever controls it, and no creature that enters later. Toxic Deluge (-X/-X) and
/// Withering Curse (-2/-2) print it.
pub fn pump_all_creatures(g: &mut dyn Game, source: ObjectId, power: i32, toughness: i32) {
    pump_creatures_where(g, source, |_, _| true, power, toughness);
}

/// "All creatures get +`P`/+`T` until end of turn" as a spell's, a mode's or an ability's whole effect: `pump_all_creatures` for
/// printed numbers. Night Incarnate and Rise of the Deathbringer (-3/-3) and Rags (-2/-2) print it.
pub fn all_creatures_get<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_all_creatures(g, item.object, P, T);
    Ok(())
}

/// "All creatures get +`P`/+`T` until end of turn. If [a creature] would die this turn, exile it instead.": the change goes to the
/// creatures there as it resolves (CR 611.2c), and the first of the card's `granted_replacements` is about the game for the rest
/// of the turn, creatures that enter later included (`replacements::make_replacement_this_turn`). Flaying Tendrils and Malicious
/// Eclipse print it (-2/-2).
pub fn all_creatures_get_and_replacement_this_turn<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_all_creatures(g, item.object, P, T);
    g.end_sentence();
    crate::replacements::make_replacement_this_turn(g, item)
}

/// "Creatures other than [these] get +`power`/+`toughness` until end of turn" (CR 611.2, 611.2c): `pump_all_creatures`, with
/// the creatures `other_than` names left out. Zenos yae Galvus's "creatures other than Zenos yae Galvus and the chosen
/// creature get -2/-2" leaves out its source and the creature it chose; `other_creatures_get` is it leaving out only the source.
pub fn pump_creatures_other_than(g: &mut dyn Game, source: ObjectId, other_than: &[ObjectId], power: i32, toughness: i32) {
    pump_creatures_where(g, source, |_, id| !other_than.contains(&id), power, toughness);
}

/// "Other creatures get +`P`/+`T` until end of turn" as a spell's or ability's whole effect: `pump_creatures_other_than`, leaving
/// out only its source (CR 611.2, 611.2c), whoever controls the rest. Harvester of Misery (-2/-2), D'Ghor Bloodletter (-1/-1,
/// "All other creatures") and Shefet Archfiend (-2/-2, "all other creatures") print it.
pub fn other_creatures_get<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_creatures_other_than(g, item.object, &[item.object], P, T);
    Ok(())
}

/// "All nonartifact creatures get -`power`/-`toughness` until end of turn" (CR 611.2c): the creatures on the battlefield at
/// this moment that `counts` accepts, whoever controls them, pumped in one instruction so state triggers wait for all of them
/// (CR 603.3b). Battle of Wolf 359 ("All nonartifact creatures get -X/-X") and Olivia's Wrath ("Each non-Vampire creature
/// gets -X/-X") print it; `pump_all_creatures` and `pump_creatures_other_than` are it with a filter that takes all or all
/// but some.
pub fn pump_creatures_where(g: &mut dyn Game, source: ObjectId, counts: impl Fn(&dyn Game, ObjectId) -> bool, power: i32, toughness: i32) {
    let creatures: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| counts(g, id)).collect();
    instruction(g, |g| {
        for id in creatures {
            crate::pump(g, source, id, power, toughness);
        }
    });
}

/// "Attacking creatures you control get +`P`/+`T` until end of turn" (CR 611.2c): the creatures `item`'s controller controls
/// that are attacking as it resolves, and none that attack or enter attacking later. Warren Warleader ("Attacking creatures
/// you control get +1/+1 until end of turn") and Painter's Studio // Defaced Gallery print it.
pub fn attacking_creatures_you_control_get<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    pump_creatures_where(g, item.object, |q, id| q.is_attacking(id) && q.controller(id) == you, P, T);
    Ok(())
}

/// "Creatures your opponents control get +`power`/+`toughness` until end of turn" (CR 611.2, 611.2c): the creatures each opponent
/// of `item`'s controller controls as it resolves, and no creature that enters later. Those creatures are returned, for what the rest of
/// the sentence does to them (Eliminate the Impossible: "If any of them are suspected, they're no longer suspected"). Sandman's Quicksand
/// (-2/-2 when its mayhem cost was paid) and Sephiroth, Planet's Heir (-2/-2) print it.
pub fn pump_creatures_your_opponents_control(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) -> Vec<ObjectId> {
    let creatures: Vec<ObjectId> = g
        .state()
        .opponents(item.controller)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .collect();
    instruction(g, |g| {
        for &id in &creatures {
            crate::pump(g, item.object, id, power, toughness);
        }
    });
    creatures
}

/// "Creatures your opponents control get +`P`/+`T` until end of turn" (CR 611.2c) as an ability's effect:
/// `pump_creatures_your_opponents_control` with the numbers fixed. Sephiroth, Planet's Heir and Massacre Wurm print it with -2/-2, Cleave Shadows with -1/-1.
pub fn creatures_your_opponents_control_get<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    pump_creatures_your_opponents_control(g, item, P, T);
    Ok(())
}

/// "Creatures you control gain trample and get +P/+T until end of turn" (CR 611.2c): `pump_creatures_you_control` and trample for
/// each of them, the creatures being those on the battlefield as it resolves. The creatures, for what the rest of the sentence does
/// to them. Craterclaw Colossus (+X/+0, X the artifacts you control), Craterhoof Behemoth (+X/+X, X the creatures) and Balmor,
/// Battlemage Captain (+1/+0) print it.
pub fn pump_and_trample_creatures_you_control(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) -> Vec<ObjectId> {
    let mut creatures = Vec::new();
    instruction(g, |g| {
        creatures = pump_creatures_you_control(g, item, power, toughness);
        for &creature in &creatures {
            crate::trample_until_end_of_turn(g, item.object, creature);
        }
    });
    creatures
}

/// "Put `n` `kind` counters on each creature you control": on the creatures `player` controls as it is read, all of them at
/// once (CR 608.2, 101.4: one event, CR 603.2c). The creatures, for what the rest of the sentence does to "those
/// creatures". Abandoned Air Temple, Elspeth, Storm Slayer, Anduril, Narsil Reforged, Gavony Township, Germination
/// Practicum, Ouroboroid and The Theorist, Jace Beleren print it.
pub fn counters_on_creatures_you_control(g: &mut dyn Game, player: PlayerId, kind: CounterKind, n: i32) -> Vec<ObjectId> {
    let creatures: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    counters_on_each(g, &creatures, kind, n);
    creatures
}

/// "Put a +1/+1 counter on each creature you control" as a spell's or ability's whole effect: on the creatures its controller
/// controls as it resolves (`counters_on_creatures_you_control`, CR 122.1, 608.2). Abandoned Air Temple, Cosmogrand Zenith (a mode),
/// Denzilore Fatehold, Gavony Township, Origin of the Avengers (chapter III) and Wilderland Scrounger print it.
pub fn plus_one_counter_on_each_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counter_on_each_creature_you_control::<{ CounterKind::PlusOne as usize }>(g, item)
}

/// "Put a +1/+1 counter on each colorless creature you control" as a spell's or ability's whole effect (CR 105.2c, 122.1, 608.2): on the
/// creatures its controller controls as it resolves that have no color then, a devoid or a face-down one among them (CR 708.2), all at
/// once (CR 101.4). Titans' Vanguard and Vannifar, Evolved Enigma (a mode) print it.
pub fn plus_one_counter_on_each_colorless_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.is_empty()).collect();
    counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Put a [kind] counter on each creature you control" as a spell's or ability's whole effect, `KIND` a `CounterKind` as `usize`
/// (CR 122.1, 608.2): on the creatures its controller controls as it resolves, all at once (`counters_on_creatures_you_control`).
/// Illicit Masquerade (impostor) and Vraska Joins Up (deathtouch) print it, and `plus_one_counter_on_each_creature_you_control` is
/// it for +1/+1 counters.
pub fn counter_on_each_creature_you_control<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_on_creatures_you_control(g, item.controller, CounterKind::ALL[KIND], 1);
    Ok(())
}

/// "Put a +1/+1 counter on each creature you control. Those creatures gain [keywords] until end of turn" (CR 608.2, 122.1, 611.2,
/// 611.2c, 702): the counters go on the creatures their controller has as it resolves, all at once (CR 101.4), and the next sentence
/// affects those same creatures - none that enters later. `KEYWORDS` is a `Keywords` as `u128`
/// (`Keywords::of(&[Keyword::Vigilance]).0`). Felidar Retreat (a mode; vigilance) and Song of Freyalise (chapter III; vigilance,
/// trample and indestructible) print it.
pub fn plus_one_counter_on_each_creature_you_control_which_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = counters_on_creatures_you_control(g, item.controller, CounterKind::PlusOne, 1);
    g.end_sentence();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Put a loyalty counter on each planeswalker you control": on the planeswalkers `item`'s controller controls as it resolves, all
/// at once (CR 608.2, 101.4: one event; CR 306.5c, 122.1e: loyalty counters). Way of the Mentor, Way of the Necromancer and the Cat
/// token of Worzel, the Protector ("{T}: Put a loyalty counter on each planeswalker you control") print it.
pub fn put_loyalty_counter_on_each_planeswalker_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let walkers: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Planeswalker)).collect();
    counters_on_each(g, &walkers, CounterKind::Loyalty, 1);
    Ok(())
}

/// "Put `N` +1/+1 counters on each creature you control and `N` loyalty counters on each other planeswalker you control" (CR 122.1,
/// 306.5b, 608.2c): what `item`'s controller controls as it resolves, every counter put at once. "Other" is other than the source
/// (CR 109.5). A planeswalker that is also a creature gets both kinds (the rulings). Ajani Steadfast and Ajani, the Greathearted
/// print it with one of each, Ajani Unyielding with five.
pub fn counters_on_your_creatures_and_other_planeswalkers<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut puts: Vec<(ObjectId, CounterKind, i32)> = Vec::new();
    for id in g.permanents_of(item.controller) {
        let types = g.chars(id);
        if types.is(CardType::Creature) {
            puts.push((id, CounterKind::PlusOne, N));
        }
        if types.is(CardType::Planeswalker) && id != item.object {
            puts.push((id, CounterKind::Loyalty, N));
        }
    }
    g.add_counters_together(&puts);
    Ok(())
}

/// The creatures `player` controls with a +1/+1 counter on them, as the ability resolves (CR 122.1, 608.2h). Armorcraft Judge and
/// Dai Li Agents count them, Chronicler of Heroes asks for one, Inspiring Call counts them and gives those same ones
/// indestructible, Sunbringer's Touch gives them trample.
pub fn creatures_you_control_with_plus_one_counters(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    q.permanents_of(player)
        .into_iter()
        .filter(|&id| q.chars(id).is(CardType::Creature) && q.obj(id).counters(CounterKind::PlusOne) > 0)
        .collect()
}

/// "Put a +1/+1 counter on each creature you control that has a +1/+1 counter on it": the creatures `item`'s controller controls
/// as it resolves with one on them (CR 608.2h), all at once (CR 608.2, 101.4: one event). Edgar, Moonlit Sovereign, Scale Blessing
/// and Slurrk, All-Ingesting print it.
pub fn plus_one_counter_on_each_creature_you_control_with_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_you_control_with_plus_one_counters(g, item.controller);
    counters_on_each(g, &creatures, CounterKind::PlusOne, 1);
    Ok(())
}

/// `n` `kind` counters on each of `objects`, all of them at once (CR 608.2, 101.4).
pub fn counters_on_each(g: &mut dyn Game, objects: &[ObjectId], kind: CounterKind, n: i32) {
    let puts: Vec<(ObjectId, CounterKind, i32)> = objects.iter().map(|&id| (id, kind, n)).collect();
    g.add_counters_together(&puts);
}

/// "Put `n` `kind` counters on each [subtype] you control": every permanent the ability's controller controls as it resolves
/// that has the subtype (CR 608.2c, 205.3), the source among them, the subtype read through the words of the source's text
/// (CR 612.2); all of them at once (CR 608.2, 101.4: one event, CR 603.2c). The permanents. Lyra, Archangel of Dawn
/// (Angels) and Ajani, Nacatl Avenger (Cats) print it, with one +1/+1 counter: `plus_one_counter_on_each_of_subtype_you_control`.
pub fn counters_on_each_of_subtype_you_control(g: &mut dyn Game, item: &StackItem, subtype: Subtype, kind: CounterKind, n: i32) -> Vec<ObjectId> {
    of_subtype_you_control(g, item, subtype, false, false, kind, n)
}

/// "Other [subtype]s you control gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): every permanent with the subtype that `item`'s
/// controller controls as it resolves but its source, the subtype read through the words of the source's text (CR 612.2), and none that
/// enters later. `SUBTYPE` is a `Subtype` as `u16` (`lands::sub`), `KEYWORDS` a `Keywords` as `u128` (`Keywords::of(&[Keyword::Flying]).0`).
/// Cosmic Spider-Man (Spiders, five keywords) and Vulture, Scheming Scavenger (Villains, flying) print it.
pub fn other_of_subtype_you_control_gain_until_end_of_turn<const SUBTYPE: u16, const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    of_subtype_you_control_gain_until_end_of_turn_but(g, item, SUBTYPE, KEYWORDS, true);
    Ok(())
}

/// "[Subtype]s you control gain [keywords] until end of turn" (CR 611.2, 611.2c, 702): `other_of_subtype_you_control_gain_until_end_of_turn`
/// with the source among them if it has the subtype: every permanent with the subtype that `item`'s controller controls as it resolves, and
/// none that enters later (a spell that made them first, as Midnight Mayhem's tokens, has resolved its first sentence). Midnight Mayhem
/// (Gremlins, menace, lifelink and haste) prints it.
pub fn of_subtype_you_control_gain_until_end_of_turn<const SUBTYPE: u16, const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    of_subtype_you_control_gain_until_end_of_turn_but(g, item, SUBTYPE, KEYWORDS, false);
    Ok(())
}

fn of_subtype_you_control_gain_until_end_of_turn_but(g: &mut dyn Game, item: &StackItem, subtype: u16, keywords: u128, other: bool) {
    let word = g.words(item.object).subtype(crate::lands::printed(subtype));
    let objects: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| !(other && id == item.object) && g.chars(id).has_subtype(word)).collect();
    instruction(g, |g| {
        for id in objects {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords(keywords)), Duration::EndOfTurn);
        }
    });
}

/// "[Subtype] creatures get +`P`/+`T` and gain [keywords] until end of turn", for every creature of the subtype on the battlefield
/// as it resolves, whoever controls it (CR 611.2c): the creatures are chosen once, in one instruction, so no creature that enters
/// later is affected. A zero `P` and `T` gives no pump, only the keywords; no keywords, only the pump. Gempalm Sorcerer (Wizards, flying), Gempalm Strider
/// (Elves, +2/+2) and Gempalm Avenger (Soldiers, +1/+1 and first strike) print it; each player's creatures of the subtype are included.
pub fn all_creatures_of_subtype_get_and_gain_until_end_of_turn<const SUBTYPE: u16, const P: i32, const T: i32, const KEYWORDS: u128>(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    let word = g.words(item.object).subtype(crate::lands::printed(SUBTYPE));
    let objects: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).has_subtype(word)).collect();
    instruction(g, |g| {
        for id in objects {
            if P != 0 || T != 0 {
                crate::pump(g, item.object, id, P, T);
            }
            if KEYWORDS != 0 {
                g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

/// "Put `n` `kind` counters on each [subtype] creature you control" (CR 122.1, 205.3, 608.2): `counters_on_each_of_subtype_you_control`
/// for the permanents of the subtype that are creatures as it resolves, so a noncreature permanent with the subtype gets none. Mindspring
/// Merfolk (Merfolk, +1/+1) and Avenger of Zendikar (Plant, +1/+1) print it.
pub fn counters_on_each_creature_of_subtype_you_control(g: &mut dyn Game, item: &StackItem, subtype: Subtype, kind: CounterKind, n: i32) -> Vec<ObjectId> {
    of_subtype_you_control(g, item, subtype, false, true, kind, n)
}

/// "Put `n` `kind` counters on each other [subtype] you control": `counters_on_each_of_subtype_you_control` without the
/// source. Thalia's Lieutenant (Humans), Rescue Retriever (Soldiers), Camellia, the Seedmiser (Squirrels), Agent Phil
/// Coulson and Doctor Spectrum (Heroes) and Vampire Socialite (Vampires) print it, with one +1/+1 counter:
/// `plus_one_counter_on_each_other_of_subtype_you_control`.
pub fn counters_on_each_other_of_subtype_you_control(g: &mut dyn Game, item: &StackItem, subtype: Subtype, kind: CounterKind, n: i32) -> Vec<ObjectId> {
    of_subtype_you_control(g, item, subtype, true, false, kind, n)
}

/// "Put a +1/+1 counter on each other [subtype] creature you control" as an ability's whole effect (CR 122.1, 205.3m, 608.2): the
/// permanents of the subtype that are creatures as it resolves, but its source; a kindred permanent that is not a creature
/// (Firdoch Core) gets none. Acid-Spewer Dragon and Belltoll Dragon (Dragons) print it.
pub fn plus_one_counter_on_each_other_creature_of_subtype_you_control<const SUBTYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    of_subtype_you_control(g, item, crate::lands::printed(SUBTYPE), true, true, CounterKind::PlusOne, 1);
    Ok(())
}

fn of_subtype_you_control(g: &mut dyn Game, item: &StackItem, subtype: Subtype, other: bool, creature: bool, kind: CounterKind, n: i32) -> Vec<ObjectId> {
    let word = g.words(item.object).subtype(subtype);
    let objects: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| !(other && id == item.object) && (!creature || g.chars(id).is(CardType::Creature)) && g.chars(id).has_subtype(word))
        .collect();
    counters_on_each(g, &objects, kind, n);
    objects
}

/// "Put a +1/+1 counter on each [subtype] you control" as an ability's whole effect, `SUBTYPE` a `Subtype` as `u16`
/// (`lands::sub`): `counters_on_each_of_subtype_you_control`. Lyra, Archangel of Dawn and Ajani, Nacatl Avenger's +2.
pub fn plus_one_counter_on_each_of_subtype_you_control<const SUBTYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_on_each_of_subtype_you_control(g, item, crate::lands::printed(SUBTYPE), CounterKind::PlusOne, 1);
    Ok(())
}

/// "[Subtype] you control get +`power`/+`toughness` until end of turn" (CR 611.2, 611.2c): the permanents of that subtype the
/// ability's controller controls as it resolves (CR 205.3), the source among them, and none that enters later, the subtype
/// read through the words of the source's text (CR 612.2). The permanents. Ran and Shaw (Dragons, +2/+0) and Summon: Esper
/// Ramuh (Wizards, +1/+0) print it.
pub fn subtype_you_control_get(g: &mut dyn Game, item: &StackItem, subtype: Subtype, power: i32, toughness: i32) -> Vec<ObjectId> {
    subtypes_you_control_get(g, item, [subtype, subtype], power, toughness)
}

/// "Dragons you control get +N/+0 until end of turn" (CR 611.2, 611.2c): `subtype_you_control_get` over Dragon, a word of the source's
/// text (CR 612). Ran and Shaw (+2/+0) and Lathliss, Dragon Queen (+1/+0) print it.
pub fn dragons_you_control_get_plus_n_zero<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    subtype_you_control_get(g, item, Subtype::Dragon, N, 0);
    Ok(())
}

/// "[Subtype] and [subtype] you control get +`power`/+`toughness` until end of turn" (CR 109.2, 611.2c): the permanents, of any
/// card type, that the ability's controller controls as it resolves and that have either subtype (a Klingon Warrior once),
/// the source among them, and none that enters later. A noncreature one is pumped too and keeps it if it is animated later
/// that turn. Each subtype is read through the words of the source's text
/// (CR 612.2). The permanents, for what the rest of the sentence does to them ("and gain trample"). Kor, Cause of Vengeance
/// ("Klingons and Warriors", +2/+2) and Gnarling Targ ("Klingons and Warriors", +2/+0) print it; `subtype_you_control_get` is it
/// with one subtype.
pub fn subtypes_you_control_get(g: &mut dyn Game, item: &StackItem, subtypes: [Subtype; 2], power: i32, toughness: i32) -> Vec<ObjectId> {
    let words = subtypes.map(|subtype| g.words(item.object).subtype(subtype));
    let objects: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| words.iter().any(|&word| g.chars(id).has_subtype(word))).collect();
    instruction(g, |g| {
        for &id in &objects {
            crate::pump(g, item.object, id, power, toughness);
        }
    });
    objects
}

/// "Put a +1/+1 counter on each other [subtype] you control" as an ability's whole effect: `counters_on_each_other_of_subtype_you_control`.
/// Thalia's Lieutenant, Rescue Retriever, Camellia, the Seedmiser, Agent Phil Coulson, Doctor Spectrum and Vampire Socialite.
pub fn plus_one_counter_on_each_other_of_subtype_you_control<const SUBTYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_on_each_other_of_subtype_you_control(g, item, crate::lands::printed(SUBTYPE), CounterKind::PlusOne, 1);
    Ok(())
}

/// "Put a +1/+1 counter on each other creature you control. Those creatures gain [keywords] until end of turn." (CR 122.1a,
/// 101.4, 608.2c, 611.2c): the creatures its controller controls as it resolves but the source get the counters together, and
/// the next sentence affects those same creatures - none that enters later, and one the counter did not stay on still
/// among them. `KEYWORDS` is a `Keywords` as `u128`. Spider-Man, Miles Morales (trample) and Dion, Bahamut's Dominant (flying)
/// print it.
pub fn plus_one_counter_on_each_other_creature_you_control_which_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    counters_on_each(g, &others, CounterKind::PlusOne, 1);
    g.end_sentence();
    instruction(g, |g| {
        for id in others {
            g.add_effect(item.object, id, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Put a +1/+1 counter on each other creature you control" as an ability's whole effect (CR 122.1, 101.4): the creatures its controller controls
/// as it resolves but its source, together. Monica Rambeau and Web-Warriors print it; Guiding Hydra after removing its counter.
pub fn plus_one_counter_on_each_other_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    counters_on_each(g, &others, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Put two +1/+1 counters on target [permanent]" (CR 122.1a, 608.2b), the first target still legal on resolution. The whole
/// effect of the sacrifice ability of Elvenking's Halls, Goblin-town, Iron Hills, Lake-town and Mirkwood (`lands::sacrifice_for_two_counters`),
/// and of Room of Refuge, Trash the Town and Silverquill Charm: with none chosen (an "up to one" slot) or none legal nothing is put on.
pub fn two_plus_one_counters_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counters_on_target::<2>(g, item)
}

/// "Put N +1/+1 counters on target [permanent]" (CR 122.1a, 608.2b), the first target still legal on resolution; with none
/// chosen or none legal nothing is put on. Primeval Bounty prints it with three; `two_plus_one_counters_on_target` is the two case.
pub fn plus_one_counters_on_target<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(object, CounterKind::PlusOne, N);
    Ok(())
}

/// "Put X +1/+1 counters on target creature, where X is that creature's power" (CR 122.1a, 608.2b, 608.2h): X is the power the
/// creature has as the ability resolves, none for a power of 0 or less (CR 107.1b), and nothing if the target is no longer
/// legal. Soul's Might and Thickest in the Thicket print it.
pub fn plus_one_counters_equal_to_its_power_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let amount = g.chars(creature).power.unwrap_or(0).max(0);
    g.add_counters(creature, CounterKind::PlusOne, amount);
    Ok(())
}

/// "Put X +1/+1 counters on target creature, where X is your life total" (CR 122.1, 608.2h): the life total as it is when the
/// ability resolves; none for a life total of 0 or less (CR 107.1b), and nothing if the first target is no longer legal (CR
/// 608.2b). Ajani, Valiant Protector and Ajani, Wise Counselor print it.
pub fn your_life_total_in_plus_one_counters_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let life = g.state().player(item.controller).life;
    if life > 0 {
        g.add_counters(creature, CounterKind::PlusOne, life);
    }
    Ok(())
}

/// "Put N [kind] counters on target [creature]" (CR 122.1, 608.2b) for a kind other than +1/+1, the first target still legal on
/// resolution; with none chosen or none legal nothing is put on. `KIND` is `CounterKind::X as usize`. Perrie, the
/// Pulverizer and Singer of Swift Rivers (shield), Alchemist's Assistant (lifelink), Lyna, Veil of Vengeance (shadow) and Armor
/// Thrull (+1/+2) print it.
pub fn put_counters_on_target<const KIND: usize, const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(object, CounterKind::ALL[KIND], N);
    Ok(())
}

/// "Distribute N +1/+1 counters among [one or more target creatures]" (CR 601.2d, 122.1): each target its share, fixed as
/// the spell or ability was put on the stack, a target illegal as it resolves left out with its share (CR 608.2b; the
/// rulings of Jade Seedstones and The Earth Crystal). Jade Seedstones, Elusive Otter's Grove's Bounty, The Earth
/// Crystal, Quirion Beastcaller and Jugan, the Rising Star (which its controller may do) print it.
pub fn distribute_plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::counters_divided(g, item, CounterKind::PlusOne);
    Ok(())
}

/// "Look at target face-down creature" (CR 708.5): the controller of the ability sees the card it is, which stays face down and shown to
/// nobody else. Nothing happens if the target is no longer legal (CR 608.2b). Aven Soulgazer and Smoke Teller print it.
pub fn look_at_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.look_at(item.controller, &[permanent]);
    Ok(())
}

/// "Turn target face-down creature face up" (CR 708.2, 708.7, 708.8): the controller of the spell or ability turns it up, even
/// where the creature is an opponent's; a manifested or cloaked instant or sorcery card is revealed and stays face down (CR
/// 701.40g, 701.58g). Nothing happens if the target is no longer legal, one already turned up included (CR 608.2b). Break Open
/// and Expose the Culprit print it.
pub fn turn_first_target_face_up(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.turn_face_up(permanent, item.controller);
    Ok(())
}

/// "You may turn [one of these] face up" (CR 708.2, 708.8) as an effect: the controller of the spell or ability may choose one of the
/// face-down permanents of `among` as it resolves, asked under `called`, and it is turned up for no cost. A manifested instant or
/// sorcery card is revealed and stays face down (CR 701.40g). Bustle and Ugin's Mastery offer the creatures they control,
/// Zimone, Mystery Unraveler the permanents.
pub fn may_turn_one_face_up(g: &mut dyn Game, item: &StackItem, among: Vec<ObjectId>, called: &'static str) -> Result<(), Suspend> {
    let face_down: Vec<ObjectId> = among.into_iter().filter(|&id| g.controller(id) == item.controller && g.obj(id).face_down).collect();
    let one = crate::select::Selection::of(crate::select::up_to(1), &[]).called(called);
    for permanent in crate::choose::select(g, item.controller, item.object, Purpose::Choose, face_down, one)? {
        g.turn_face_up(permanent, item.controller);
    }
    Ok(())
}

/// "Target [player] skips all combat phases of their next turn" (CR 500.11, 614.10): of the next turn that player begins, however
/// many combat phases it would have; a target no longer legal skips nothing (CR 608.2b). False Peace and Empty City Ruse print it.
pub fn target_player_skips_combat_phases_of_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.skip_combat_phases_of_next_turn(item, player);
    }
    Ok(())
}

/// "Put a +1/+1 counter on [this permanent]" (CR 122.1), the ability's source: none once it has left the battlefield, as a
/// new object it is another (CR 400.7). The whole effect of a trigger or ability of Essence Channeler, Ajani Resolute's
/// Ajani's Pridemate token, Leonardo, Cutting Edge, Blood Hustler, Cryptic Trilobite, Gau, Feral Youth, Hired Claw, Ivora,
/// Insatiable Heir, Laelia, the Blade Reforged, Questing Druid, Shang-Chi and the Ten Rings, Battle-Scarred Survivalist,
/// Tireless Tracker, Youthful Valkyrie and Savior of the Sleeping.
pub fn plus_one_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Draw cards equal to its power" (CR 121.1, 608.2h): the power of the ability's source as the ability resolves, or as it last was on the
/// battlefield if it has left (CR 113.7a); none for a power of 0 or less (CR 107.1b). Prime Speaker Zegana, Gregor, Shrewd
/// Magistrate and the creatures Doom Weaver pairs print it.
pub fn draw_cards_equal_to_this_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = crate::targets::power_or_last_known(g, item.object).max(0) as u32;
    draw(g, item, cards)
}

/// "Put a +1/+1 counter on [this creature] and draw a card" (CR 122.1, 121.1): both, in one effect. The counter goes on only while
/// the source is still the permanent that triggered (CR 400.7), the card is drawn whatever became of it. Sunstar Lightsmith,
/// Thought Shucker and Kraum, Violent Cacophony print it.
pub fn plus_one_counter_on_this_and_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    draw(g, item, 1)
}

/// "Put a +1/+1 counter on [this creature], then scry N" and "... and scry N" (CR 122.1, 701.22, 608.2c). The counter goes on only while
/// the source is still the permanent that triggered (CR 400.7), the scry is done whatever became of it. Tenth District Legionnaire,
/// Trelasarra, Moon Dancer, Neva, Stalked by Nightmares, Syr Ginger, the Meal Ender, Colleen Wing, Street Samurai, Falcon, Joaquin
/// Torres, Battlewise Hoplite, Warden of the Inner Sky, Poised Practitioner, Littjara Kinseekers and Hawkeye, Bowslinger (one each)
/// print it.
pub fn plus_one_counter_on_this_and_scry<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    scry(g, item, N)
}

/// "You may put a [kind] counter on [this permanent]" (CR 122.1, 608.2d), `KIND` being `CounterKind::X as usize`: asked of the
/// ability's controller as it resolves, and only while the source is still the permanent that triggered; once it has left the
/// battlefield it is a new object (CR 400.7), so nothing is asked and nothing is put. Nor is it asked where the counter can't be put
/// on it (Solemnity): an impossible option can't be chosen (CR 608.2d). Mold Adder and Taurean Mauler (+1/+1),
/// Beastmaster Ascension (quest), Vile Requiem and the other enchantments that gain a verse counter each upkeep, and the Bakus (ki)
/// print it.
pub fn may_put_a_counter_on_this<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if can_take_counters(g, item.object, CounterKind::ALL[KIND]) && ask_may_this_card(g, item, Purpose::PutCounters(CounterKind::ALL[KIND], 1))? {
        counters_on_self::<KIND, 1>(g, item)?;
    }
    Ok(())
}

/// Whether nothing keeps counters of `kind` from being put on `object` (CR 122.6, 101.2), for an effect that offers to put them: an
/// impossible option can't be chosen (CR 608.2d), so nothing is asked then. A ban is on permanents, and a card in another zone takes
/// them (Solemnity's ruling on suspended cards); a phased-out permanent is treated as though it doesn't exist (CR 702.26b).
fn can_take_counters(g: &dyn Game, object: ObjectId, kind: CounterKind) -> bool {
    match g.obj(object).zone.kind() {
        ZoneKind::PhasedOut => false,
        ZoneKind::Battlefield => !g.counters_banned(object, g.controller(object), kind),
        _ => true,
    }
}

const COUNTERS_FOR_ITS_POWER: Question = Question::new(
    "CountersForItsPower",
    "put X +1/+1 counters on it, where X is that creature's power?",
    "X +1/+1 counters, X being the power of the creature the ability triggered for",
    "Put the counters",
    "Don't",
);

/// "You may put X +1/+1 counters on [this creature], where X is that creature's power" (CR 603.5, 608.2d, 608.2h), "that creature"
/// being the one the trigger is about: X is its power as the ability resolves, or as it last was on the battlefield if it has left.
/// The ability's controller decides as it resolves. Nothing is asked when no counter could be put: a power of 0 or less (CR 107.1b),
/// this creature gone (CR 400.7), or counters that can't be put on it. Hamletback Goliath and Kresh the Bloodbraided print it.
pub fn may_put_counters_for_that_creatures_power_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let x = crate::targets::power_or_last_known(g, creature);
    if x > 0 && can_take_counters(g, item.object, CounterKind::PlusOne) && ask_may_this_card(g, item, Purpose::Ask(&COUNTERS_FOR_ITS_POWER))? {
        g.add_counters(item.object, CounterKind::PlusOne, x);
    }
    Ok(())
}

/// "Put a +1/+1 counter on [this creature] and you gain 1 life" (CR 122.1, 119.3): the counter goes on only while the source is
/// still the permanent that triggered (CR 400.7), the life is gained whatever became of it. Syr Vondam, Sunstar Exemplar and
/// Shabraz, the Skyshark print it.
pub fn plus_one_counter_on_this_and_gain_a_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counter_on_this_and_gain_life::<1>(g, item)
}

/// "Put a +1/+1 counter on [this creature] and you gain `LIFE` life" (CR 122.1, 119.3): `plus_one_counter_on_this_and_gain_a_life`
/// for any amount of life. Wildgrowth Walker (3) prints it.
pub fn plus_one_counter_on_this_and_gain_life<const LIFE: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counter_on_this(g, item)?;
    gain_life(g, item, LIFE)
}

/// "Put a +1/+1 counter on [this creature] and it deals 1 damage to each opponent" (CR 122.1, 120.3): the counter goes on only while
/// the source is still the permanent that triggered (CR 400.7); one that has left deals the damage as it last existed (CR 113.7a).
/// Vivi Ornitier and Brallin, Skyshark Rider print it.
pub fn plus_one_counter_on_this_and_it_damages_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counter_on_this(g, item)?;
    damage_each_opponent(g, item, 1);
    Ok(())
}

/// "Put X +1/+1 counters on [this creature]" (CR 122.1, 107.3): the X announced for or paid into the ability, on its source as it is
/// now; a source that has left the battlefield is a new object (CR 400.7) and gets none. Stature, Size Shifter's power-up and
/// Wildborn Preserver's reflexive ability print it.
pub fn x_plus_one_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    x_counters_on_self::<{ CounterKind::PlusOne as usize }>(g, item)
}

/// "Put a +1/+1 counter on it", "it" the permanent the trigger is about (its subject, not a target): nothing if it is no longer
/// on the battlefield by now, a new object (CR 400.7, 608.2b). Curse of Predation, Securitron Squadron, Miriam, Herd Whisperer,
/// Growing Dread, Rite of Passage and Vraska, Swarm's Eminence print it.
pub fn plus_one_counter_on_that_permanent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = item.subject.object().filter(|&p| crate::targets::permanent(g, p)) {
        g.add_counters(permanent, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// "Whenever enchanted player is attacked, [you do A]. Each opponent attacking that player does the same" (CR 506.2, 303.4):
/// the players who do A, read as the ability resolves: the Aura's controller (`item.controller`) first, then each opponent of
/// that controller who has a creature attacking the enchanted player then (their creature may be gone, and a planeswalker that
/// player controls is not that player). An Aura that has left is read as it last was (CR 608.2h).
/// Curse of Opulence, Verbosity, Vitality, Disturbance and Bounty print it.
pub fn controller_and_each_opponent_attacking_enchanted_player(g: &mut dyn Game, item: &StackItem) -> Vec<PlayerId> {
    let Some(enchanted) = g.obj(item.object).attached_player else { return Vec::new() };
    let attackers: Vec<(ObjectId, Target)> = g.state().attackers.iter().map(|a| (a.id, a.target)).collect();
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let mut makers = vec![item.controller];
    for p in opponents {
        if attackers.iter().any(|&(id, target)| target == Target::Player(enchanted) && g.controller(id) == p) {
            makers.push(p);
        }
    }
    makers
}

/// "This Vehicle becomes an artifact creature. Put `N` +1/+1 counters on it" (CR 301.7, 611.2a, 122.1): with no duration said it
/// stays an artifact creature for as long as it is on the battlefield, still a Vehicle, its printed power and toughness and the
/// counters making it. Done to the permanent whose ability this is, so a Vehicle that has left the battlefield by the time the
/// ability resolves is a new object and gets nothing (CR 400.7). The exhaust ability of Invasion Submersible (three counters) and
/// Rangers' Refueler (one) is it.
pub fn this_vehicle_becomes_artifact_creature_with_plus_one_counters<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::Indefinite);
    g.add_counters(item.object, CounterKind::PlusOne, N);
    Ok(())
}

/// "Put two +1/+1 counters on [this permanent]" (CR 122.1, 201.5): the ability's source, not a new object once it has
/// left the battlefield (CR 400.7). The whole effect of a trigger or ability of Brave Brawler, Demon Wall, Knight of Autumn,
/// Loki Laufeyson, Serpent Specialist, Silent Hallcreeper (a mode), Titanbones, Towering Heart, Viv Vision, Teen Synthezoid, Volcanic Villain and Ygra,
/// Eater of All; one step of the effect of Extremis Elite, Thanos, the Mad Titan, Ultron Drone and Unliving Legionnaire.
pub fn two_plus_one_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 2);
    Ok(())
}

/// "Put three +1/+1 counters on [this permanent]" (CR 122.1, 201.5): the ability's source, not a new object once it has left the
/// battlefield (CR 400.7). The whole effect of an ability of Aerial Doombot (power-up) and Guardian of the Halls.
pub fn three_plus_one_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, 3);
    Ok(())
}

/// "Put that many +1/+1 counters on [this permanent]" (CR 122.1, 603.2c) after a "whenever you ... one or more" trigger
/// with `.once_per_batch()`: one counter for each object of the batch the trigger saw, counted even for one that has since
/// left. The ability's source, not a new object once it has left the battlefield (CR 400.7). The whole effect of Marauding
/// Mako's and Scrounging Skyray's triggers.
pub fn that_many_plus_one_counters_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = g.event_objects(item).len() as i32;
    g.add_counters(item.object, CounterKind::PlusOne, many);
    Ok(())
}

/// "[This creature] gets +`P`/+`T` until end of turn" (CR 611.2a, 613.4c): a continuous effect from the ability's source, which
/// does nothing once the source has left the battlefield (CR 400.7). Each resolution adds its own, and they stack. The whole
/// effect of an ability of Attercop, Basking Rootwalla, Blazing Rootwalla, Boughside Wanderers, Burnout Bashtronaut, Desolation
/// Prowler, Diviner of Victory, Flameblade Adept, Hydro-Man, Fluid Felon, Knight of Dusk's Shadow, Mausoleum Wanderer,
/// Nighthowl Pursuer, Ravine Raider, Remnant Elemental, Ruby, Daring Tracker, Skilled Battlecarver, Slickshot Show-Off, Undulating Witness, Veyran, Voice of Duality
/// and Woodland Weavemaster.
pub fn this_gets<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::pump(g, item.object, item.object, P, T);
    Ok(())
}

/// "[This creature] gets +`P`/+`T` and gains menace until end of turn" (CR 611.2a, 613.4c, 702.111): one instruction ("gets +1/+0 and
/// gains menace") of two continuous effects from the ability's source, both of which do nothing once it has left the battlefield
/// (CR 400.7). Flame-Chain Mauler and Inner Demons Gangsters (+1/+0) and Immolation Shaman (+3/+3) print it.
pub fn this_gets_and_gains_menace<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets_and_gains(g, item, P, T, Keyword::Menace)
}

/// "[This creature] gets +`P`/+`T` and gains `keyword` until end of turn" (CR 611.2a, 613.4c): one instruction of two continuous
/// effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7). The body of the
/// `this_gets_and_gains_*` abilities, and called directly for a keyword only one card prints this way: Chandra's Pyreling
/// (+1/+0 and double strike) and Bitterblade Warrior (+1/+0 and deathtouch).
pub fn this_gets_and_gains(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32, keyword: Keyword) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        crate::pump(g, item.object, item.object, power, toughness);
        if g.is_on_battlefield(item.object) {
            gain_until_end_of_turn(g, item.object, item.object, keyword);
        }
        Ok(())
    })
}

/// "[This creature] gets +`P`/+`T` and gains first strike until end of turn" (CR 611.2a, 613.4c, 702.7): one instruction of two
/// continuous effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7).
/// Fangblade Brigand, its other face Fangblade Eviscerator and Veteran Guardmouse (+1/+0) print it.
pub fn this_gets_and_gains_first_strike<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets_and_gains(g, item, P, T, Keyword::FirstStrike)
}

/// "[This creature] gets +`P`/+`T` and gains trample until end of turn" (CR 611.2a, 613.4c, 702.19): one instruction of two
/// continuous effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7).
/// Dwarven Berserker (+3/+0), Giant Shark (+2/+0) and Wrecking Gecko (+4/+4) print it.
pub fn this_gets_and_gains_trample<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets_and_gains(g, item, P, T, Keyword::Trample)
}

/// "[This creature] gets +`P`/+`T` and gains lifelink until end of turn" (CR 611.2a, 613.4c, 702.15): one instruction of two
/// continuous effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7).
/// Dashing Bloodsucker (+2/+0), Inkshape Demonstrator and Yellowjacket, Heartless Marauder (+1/+0) print it.
pub fn this_gets_and_gains_lifelink<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets_and_gains(g, item, P, T, Keyword::Lifelink)
}

/// "[This creature] gets +`P`/+`T` and gains flying until end of turn" (CR 611.2a, 613.4c, 702.9a): one instruction of two
/// continuous effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7).
/// Brightfield Glider (+1/+2, when it attacks while saddled), Kithkeeper (+3/+0) and Hyalopterous Lemure (-1/-0) print it.
pub fn this_gets_and_gains_flying<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets_and_gains(g, item, P, T, Keyword::Flying)
}

/// "[This creature] gets +`P`/+`T` and gains indestructible until end of turn" (CR 611.2a, 613.4c, 702.12): one instruction of
/// two continuous effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7).
/// Weathered Sentinels (+3/+3, when it attacks) and Icehide Troll (+2/+0) print it.
pub fn this_gets_and_gains_indestructible<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets_and_gains(g, item, P, T, Keyword::Indestructible)
}

/// "[This creature] gets +`P`/+`T` and gains vigilance until end of turn" (CR 611.2a, 613.4c, 702.20): one instruction of two
/// continuous effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7).
/// Kulrath Mystic (+2/+0) and Loxodon Eavesdropper (+1/+1) print it.
pub fn this_gets_and_gains_vigilance<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets_and_gains(g, item, P, T, Keyword::Vigilance)
}

/// "This creature can block an additional creature this turn" (CR 509.1a): an effect on the ability's source that raises how
/// many attacking creatures it may block by one, until end of turn. Two activations add up (`BlockCapacity::total`). Luminous
/// Guardian ({2}), Mounted Archers ({W}), Anurid Swarmsnapper ({1}{G}) and Coastline Chimera ({1}{W}) print it.
pub fn this_can_block_an_additional_creature_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::BlockCapacity(BlockCapacity::Additional(1)), Duration::EndOfTurn);
    Ok(())
}

/// Every creature on the battlefield right now, whoever controls it, in battlefield order: what "all creatures" means as a
/// spell resolves (CR 608.2c). Day of Judgment, Wrath of God and Starfall Invocation destroy them.
pub fn creatures_on_the_battlefield(g: &dyn Game) -> Vec<ObjectId> {
    g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature)).collect()
}

/// "Destroy all creatures." Every creature goes at once, in battlefield order (CR 701.8a, 101.4); regeneration and
/// indestructible are the verb's business. Day of Judgment prints it.
pub fn destroy_all_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_on_the_battlefield(g);
    g.destroy_all(&creatures);
    Ok(())
}

/// "Destroy [these permanents]. You gain `life` life for each [permanent] destroyed this way": one destroy event (CR 701.8a, 101.4) and one
/// life gain for the number of permanents that really left the battlefield (CR 119.3, 608.2c): an indestructible permanent or a
/// regeneration shield saves its own and buys no life, and nothing destroyed gains nothing. Fumigate, Ob Nixilis, the Ascended and
/// Paraselene (1 life each), Multani's Decree and Righteous Fury (2 life each) print it.
pub fn destroy_all_and_gain_life_for_each_destroyed(g: &mut dyn Game, you: PlayerId, doomed: &[ObjectId], life: i32) {
    let destroyed = g.destroy_all(doomed);
    g.gain_life(you, life * destroyed.count() as i32);
}

/// "Destroy all creatures. They can't be regenerated." (CR 701.19c). Wrath of God and Damnation print it.
pub fn destroy_all_creatures_no_regen(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = creatures_on_the_battlefield(g);
    g.destroy_all_no_regen(&creatures);
    Ok(())
}

/// "Destroy all artifacts, creatures, and lands. They can't be regenerated" (CR 701.19c): every one of them on the battlefield,
/// whoever controls it, destroyed at once. Jokulhaups and Obliterate print it.
pub fn destroy_all_artifacts_creatures_and_lands_no_regen(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| [CardType::Artifact, CardType::Creature, CardType::Land].iter().any(|&kind| g.chars(id).is(kind)))
        .collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

/// "Destroy all [card type]" as a spell's whole effect, `TYPE` a `CardType` as `u8`: every permanent of that type on the
/// battlefield as the spell resolves, whoever controls it, destroyed at once (CR 701.8a, 608.2c, 101.4); regeneration and
/// indestructible are the verb's business. Armageddon (lands) and Tranquility (enchantments) print it.
pub fn destroy_all_of_type<const TYPE: u8>(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).types.0 & (1 << TYPE) != 0).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Destroy all artifacts, creatures, and enchantments" (CR 701.8a): every one of them on the battlefield, whoever controls it,
/// destroyed at once, the source too if it is one. Magus of the Disk and Nevinyrral's Disk print it.
pub fn destroy_all_artifacts_creatures_and_enchantments(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let doomed = |id: &ObjectId| [CardType::Artifact, CardType::Creature, CardType::Enchantment].iter().any(|&kind| g.chars(*id).is(kind));
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(doomed).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Destroy all other creatures" (CR 701.8a): every creature on the battlefield except the source of the ability, whoever controls
/// it, destroyed at once. Amalia Benavides Aguirre, Myojin of Cleansing Fire and Novablast Wurm print it.
pub fn destroy_all_other_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let doomed: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| id != item.object).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Destroy all [subtype]" as a spell's whole effect, `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): every permanent on the
/// battlefield with the subtype as the spell resolves, whoever controls it, destroyed at once (CR 701.8a, 608.2c, 101.4), the
/// subtype read through the words of the spell's text (CR 612.2), so a text change ("Plains" to "Islands") changes what it
/// destroys. Flashfires (Plains), Tsunami and Boil (Islands) and Acid Rain (Forests) print it.
pub fn destroy_all_of_subtype<const SUBTYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let word = g.words(item.object).subtype(crate::lands::printed(SUBTYPE));
    let doomed: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).has_subtype(word)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Destroy all non-[subtype] creatures", `SUBTYPE` a `Subtype` as `u16` (`lands::sub`): every creature on the battlefield without the
/// creature type as the spell or ability resolves, whoever controls it, destroyed at once (CR 701.8a, 608.2c, 101.4), the type read
/// through the words of the source's text (CR 612.2). It spares its own source only while that has the type. Wakening Sun's Avatar
/// (Dinosaur), Crux of Fate (Dragon) and Hythonia the Cruel (Gorgon) print it.
pub fn destroy_all_creatures_not_of_subtype<const SUBTYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let word = g.words(item.object).subtype(crate::lands::printed(SUBTYPE));
    let doomed: Vec<ObjectId> = creatures_on_the_battlefield(g).into_iter().filter(|&id| !g.chars(id).has_subtype(word)).collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Target creature can't block this turn" (CR 509.1b, 611.2a): the resolving object's first target, if it is still legal (CR
/// 608.2b), can't block until end of turn - an effect on the creature, not an ability it gains. Zirda, the Dawnwaker, Aragorn,
/// King of Gondor (up to one target) and Hawkeye, Master Marksman print it.
pub fn first_target_cant_block_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
    }
    Ok(())
}

/// "[This] deals `N` damage to [target]. If it's a creature, it can't block this turn." (CR 120.3, 509.1b, 611.2a): the target is
/// judged a creature as the damage is about to be dealt. The restriction is an effect on that creature, not an ability it gains; it
/// does not depend on the damage, and one that dies is a new object it does not follow (CR 400.7). Nothing at a target no longer
/// legal (CR 608.2b). Duel Tactics and Mugging (whose target is always a creature) and Searing Barb print it.
pub fn damage_first_target_and_a_creature_cant_block_this_turn<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = crate::targets::object(g, item, 0).filter(|&id| g.chars(id).is(CardType::Creature));
    crate::damage_target(g, item, 0, N);
    g.end_sentence();
    if let Some(creature) = creature {
        g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
    }
    Ok(())
}

/// "Target creature can't attack or block this turn" (CR 508.1c, 509.1b, 611.2a): the resolving object's first target, if it is
/// still legal (CR 608.2b), gets both restrictions until end of turn, as one instruction (CR 608.2c) - effects on the creature, not
/// abilities it gains, and a creature already declared as an attacker or blocker stays in the combat (CR 506.4a, the rulings).
/// Endbringer, Thundersong Trumpeter, Alchemist's Vial, Briber's Purse and Off Balance print it.
pub fn first_target_cant_attack_or_block_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        instruction(g, |g| {
            g.add_effect(item.object, creature, EffectKind::CantAttack, Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
        });
    }
    Ok(())
}

/// "[Up to one] target creature can't attack or block until your next turn" (CR 508.1c, 509.1b, 611.2a): both restrictions
/// start together and end as the ability's controller's next turn begins. Nothing happens if the first target is no longer legal
/// (CR 608.2b). Spara's Adjudicators and Kaito, Dancing Shadow print it.
pub fn first_target_cant_attack_or_block_until_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let until = Duration::UntilNextTurnOf(item.controller);
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::CantAttack, until);
        g.add_effect(item.object, creature, EffectKind::CantBlock, until);
    });
    Ok(())
}

/// "[Up to one] target creature gets +P/+T until your next turn" (CR 611.2a): the effect lasts until the next turn of the ability's
/// controller begins, whether or not its source stays, and there is none if no creature was chosen or the target is no longer legal
/// (CR 608.2b). Garruk, Veiled Butcher, Jace, Telepath Unbound, Oko, Lorwyn Liege, Wasp, Shrinking Savior, Liliana, the Last Hope,
/// Mu Yanling, Celestial Wind and the Fungi Cavern of Lost Mine of Phandelver print it.
pub fn target_creature_gets_until_your_next_turn<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::Pump(P, T), Duration::UntilNextTurnOf(item.controller));
    Ok(())
}

/// "Target creature can't attack this turn" (CR 508.1c, 611.2a): the resolving object's first target, if it is still legal (CR
/// 608.2b), can't attack until end of turn - an effect on the creature, not an ability it gains. A creature already declared as
/// an attacker stays in the combat (CR 506.4a). Netter en-Dal and Martyred Rusalka print it.
pub fn first_target_cant_attack_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::CantAttack, Duration::EndOfTurn);
    }
    Ok(())
}

/// "Flip a coin. If you lose the flip, sacrifice this [permanent]" (CR 705.1, 701.21a). Planar Chaos and Volatile Rig print it.
pub fn flip_or_sacrifice_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    if !won {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

/// "Flip a coin. If you lose the flip, return this creature to its owner's hand" (CR 705.1, 400.3): the ability's controller
/// makes the flip, and a lost flip returns the source. Scoria Wurm (upkeep trigger) and Wild Wurm (enters trigger) print it.
pub fn flip_or_return_this_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.flip_coin(item.controller) {
        return Ok(());
    }
    g.end_sentence();
    return_this_to_hand(g, item)
}

/// "Flip a coin until you lose a flip" (CR 705.2): the number of flips the player won before the one they lost. Crazed Firecat and
/// Mirror March print it.
pub fn flip_until_you_lose(g: &mut dyn Game, player: PlayerId) -> u32 {
    let mut won = 0;
    while g.flip_coin(player) {
        won += 1;
    }
    won
}

/// "Proliferate." (CR 701.34a): the ability's controller chooses any number of permanents and players with a counter, and each
/// chosen one gets another counter of each kind already there; choosing none still proliferates. Cankerbloom, Evolution
/// Sage and Karn's Bastion print it.
pub fn proliferate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.proliferate(item.controller, item.object)
}

/// "Proliferate twice" (CR 701.34a): the whole action done, then done again, each with its own choice of permanents and players,
/// the counters the first gave there for the second to read; nobody gets priority between (Contagion Engine's rulings). Agent
/// Frank Horrigan, Contagion Engine and Ezuri, Stalker of Spheres print it.
pub fn proliferate_twice(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    proliferate(g, item)?;
    g.end_sentence();
    proliferate(g, item)
}

/// "Proliferate. Draw a card." (CR 701.34a, 121.1): two sentences, followed in the order written (CR 608.2c); the card is drawn
/// whatever was chosen, nothing included. Contentious Plan and Steady Progress print it.
pub fn proliferate_then_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    proliferate(g, item)?;
    g.end_sentence();
    draw(g, item, 1)
}

/// "Draw N cards" (CR 121.1). Chromatic Star and Mind Stone print "draw a card"; Coveted Jewel and Bankrupt in Blood draw
/// three.
pub fn draw(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    g.draw(item.controller, n);
    Ok(())
}

/// "Draw a card for each creature that died under your control this turn" (CR 700.4): counted as the instruction is followed, so
/// creatures that died in response, or by an earlier instruction of the same spell (CR 608.2c), are among them; tokens too. Body
/// Count and Season of Loss print it.
pub fn draw_for_each_of_your_creatures_that_died(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let died = crate::history::creatures_died_this_turn(g, Some(item.controller)) as u32;
    draw(g, item, died)
}

const PAY_TO_DRAW: Question = Question::new("DrawCard", "pay {cost} to draw a card?", "", "Pay {cost}", "Don't pay");

/// "You may pay [cost]. If you do, draw a card." (CR 608.2d, 118.12, 121.1) as the ability resolves: its controller is asked
/// whether to pay `payment`, and draws one card only if they did. Venus, Torn Between Worlds ({U}), Uhura, Xenolinguist and Mentor
/// of the Meek ({1}) print it.
pub fn may_pay_to_draw(g: &mut dyn Game, item: &StackItem, payment: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, payment, &PAY_TO_DRAW)? {
        draw(g, item, 1)?;
    }
    Ok(())
}

/// "If you have fewer than N cards in hand, draw cards equal to the difference" (CR 121.1, 608.2h): N less the cards in hand as the ability
/// resolves, none once the hand has reached N. The "if" is `crate::fewer_than_cards_in_hand`. Krang, Master Mind (four), Kozilek, the Great
/// Distortion, Damia, Sage of Stone (seven), Doctor Octopus, Master Planner (eight) and The Ten Rings (ten) print it.
pub fn draw_up_to_cards_in_hand<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let held = crate::cards_in_hand(g, item.controller) as u32;
    draw(g, item, N.saturating_sub(held))
}

/// "That player draws an additional card" (CR 121.1, 504.1, 603.2): the player the trigger's event is about - the one whose draw step began -
/// draws one card, if still in the game. Howling Mine and Dictate of Kruphix print it, and Norn's Decree "the attacking player draws a
/// card".
pub fn that_player_draws_an_additional_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() && g.state().in_game(player) {
        g.draw(player, 1);
    }
    Ok(())
}

/// "That player draws CARDS cards" (CR 121.1, 603.2): the player the trigger's event is about, whoever controls the source.
/// Font of Mythos (two, in each draw step) and Ghirapur Orrery (three, in each upkeep) print it.
pub fn that_player_draws<const CARDS: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.draw(player, CARDS);
    }
    Ok(())
}

/// "You gain LIFE life and draw CARDS card(s)" (CR 119.3, 121.1): the controller gains the life, then draws. Candy Trail and
/// Chevill, Bane of Monsters print it with 3 life and a card, Inspiring Overseer with 1 life and a card.
pub fn gain_life_then_draw<const LIFE: i32, const CARDS: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_life(g, item, LIFE)?;
    draw(g, item, CARDS)
}

/// "You gain LIFE life and scry N" (CR 119.3, 701.22, 608.2c): the controller gains the life, then scries. Kutzil's Flanker and Senu,
/// Keen-Eyed Protector and Oji, the Exquisite Blade (two and two), Holy Cow (two and one) and Compassionate Healer, Fleshtaker, Samite
/// Herbalist, Wakandan Tusker and Krydle of Baldur's Gate (one and one) print it.
pub fn gain_life_and_scry<const LIFE: i32, const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_life(g, item, LIFE)?;
    scry(g, item, N)
}

/// "You draw a card and gain N life" (CR 121.1, 119.1, 608.2c): one sentence, so the draw and the life gain are done in turn.
/// Tam, Observant Sequencer's Deep Sight (one life), Spider-UK and Surgical Precision (two) and Vigorbloom Charm (three) print it.
pub fn draw_a_card_and_gain_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw(g, item, 1)?;
    g.end_sentence();
    gain_life(g, item, N)
}

/// "Draw a card, then scry N" and "Draw a card. Scry N" (CR 121.1, 701.22, 608.2c): the card drawn is not among those looked at. Serum
/// Visions, Serum Sovereign and Serum Visionary (two each) print it.
pub fn draw_a_card_then_scry<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw(g, item, 1)?;
    scry(g, item, N)
}

/// "Draw a card" (CR 121.1) as the whole of an ability: one card for its controller. Ellivere of the Wild Court, Teferi's Imp, the Clue
/// and Blood tokens (CR 111.10f, 111.10g), a blitzed creature and empower's Jace print it.
pub fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw(g, item, 1)
}

/// "Discard a card" (CR 701.9a) as the whole of an ability: one card of its controller's choice; with an empty hand nothing is
/// discarded. Teferi's Imp and Pale Rider of Trostad print it.
pub fn discard_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::discard_chosen(g, item.controller, item.object, 1)?;
    Ok(())
}

/// "This creature phases out" (CR 702.26b): the ability's source, if it is still on the battlefield (CR 400.7). Creeping Inn prints it.
pub fn this_phases_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.phase_out(&[item.object]);
    Ok(())
}

/// "Target creature phases out" (CR 702.26b, 115.1): the first target, or nothing when none was chosen or it is no longer legal
/// (CR 608.2b). Shimmering Efreet and Talon Gates of Madara (up to one) print it, and Reality Ripple of an artifact, creature or
/// land.
pub fn target_creature_phases_out(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.phase_out(&crate::targets::legal_objects(g, item));
    Ok(())
}

/// "Draw CARDS cards and create TREASURES Treasure tokens" (CR 121.1, 111.10a, 608.2c): the draw is finished before the tokens are
/// made, and the Treasures, made by one instruction, are created together as one event (so "whenever one or more tokens enter"
/// triggers once, CR 603.2c). Deadly Dispute and Seize the Spoils (two cards, a Treasure), The Sackville-Bagginses and Redrock
/// Sentinel (a card, a Treasure), and Big Score and Unexpected Windfall (two cards, two Treasures) print it.
pub fn draw_cards_and_create_treasures<const CARDS: u32, const TREASURES: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw(g, item, CARDS)?;
    g.end_sentence();
    crate::tokens::create_by_rule(g, item.controller, &crate::tokens::TREASURE, TREASURES, false)?;
    Ok(())
}

/// "You draw a card and lose 1 life" (CR 121.1, 119.3): the controller draws, then loses the life. Plumb the Forbidden,
/// Robot Domination (before its counter) and Elegy Acolyte print it.
pub fn draw_a_card_and_lose_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.lose_life(item.controller, 1);
    Ok(())
}

/// "Draw a card, then you lose life equal to the number of cards in your hand" (CR 121.1, 119.3): the cards are counted once the draw is
/// done (CR 608.2c), the card drawn among them; no life is lost for an empty hand. Castle Locthwain and Vislor Turlough print it.
pub fn draw_a_card_then_lose_life_equal_to_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    g.draw(you, 1);
    let cards = g.state().zone(Zone::hand(you)).len() as i32;
    if cards > 0 {
        g.lose_life(you, cards);
    }
    Ok(())
}

/// "You draw two cards and you lose 2 life" (CR 121.1, 119.3): the controller draws, then loses the life, which is lost even when
/// the library was empty (CR 121.4). Night's Whisper, Thunder of Unity (chapter I) and Derelict Attic print it.
pub fn draw_two_cards_and_lose_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.lose_life(item.controller, 2);
    Ok(())
}

/// "Reveal the top card of your library and put that card into your hand. You lose life equal to its mana value" (CR 701.20,
/// 119.3): the reveal and the move are one instruction, the life lost is the value as it was revealed (CR 608.2h); nothing from
/// an empty library. Dark Confidant and Darkstar Augur print it.
pub fn reveal_top_card_to_hand_you_lose_life_equal_to_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(value) = crate::library::reveal_top_to_hand(g, item.controller) {
        g.lose_life(item.controller, value as i32);
    }
    Ok(())
}

/// "Draw N cards, then put two cards from your hand on top of your library in any order" (CR 121.1, 401.4): the two are
/// chosen together (CR 608.2d) and put back one at a time in the order chosen, so the last chosen ends on top; either may be
/// a card that was already in hand (ruling 2024-06-07), not only one of the N just drawn. Brainsurge (four), Brainstorm and
/// Jace, the Mind Sculptor's 0 ability (three) print it.
pub fn draw_then_put_two_back(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    g.draw(item.controller, n);
    put_cards_from_hand_on_top(g, item.controller, item.object, 2)
}

/// "Draw two cards, then put a card from your hand on top of your library" (CR 121.1, 401.4): any card in the hand by then. Conch
/// Horn and Survivor of the Unseen print it.
pub fn draw_two_then_put_a_card_on_top(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    put_cards_from_hand_on_top(g, item.controller, item.object, 1)
}

/// "[Player] chooses N cards from their hand and puts them on top of their library in any order" (CR 608.2d, 401.4): the cards are
/// chosen together (as many as the hand holds, up to `n`) and put back one at a time in the order chosen, so the last chosen ends
/// on top. Brainstorm, Riverwise Augur, Brainsurge and Jace, the Mind Sculptor's 0 ability (two, through
/// `draw_then_put_two_back`) and Stunted Growth (three, for the player it targets) print it.
pub fn put_cards_from_hand_on_top(g: &mut dyn Game, player: PlayerId, source: ObjectId, n: u32) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let cards = crate::choose::select(g, player, source, Purpose::PutOnTop, hand, crate::select::cards(crate::select::as_many_as_can(n)))?;
    // The last card chosen ends up on top.
    let order: Vec<ObjectId> = cards.iter().rev().copied().collect();
    g.put_into_library(&order, LibraryPlace::Top);
    Ok(())
}

/// "Draw two cards, then put `N` cards from your hand on the bottom of your library" (CR 121.1, 401.4): the controller draws two, then
/// chooses `N` cards of the hand (fewer if the hand has fewer) to put on the bottom, in the order chosen. Sawtooth Loon (two) and Jace,
/// Multiverse Architect (one) print it.
pub fn draw_two_then_put_on_the_bottom<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let rule = crate::select::cards(crate::select::as_many_as_can(N));
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::PutOnBottom, hand, rule)?;
    g.put_into_library(&chosen, LibraryPlace::Bottom);
    Ok(())
}

/// "Put [up to one] target ... card from your graveyard on top of your library" (CR 401.4): the first target, to the top of its
/// owner's library; nothing when it is no longer a legal target (CR 608.2b) or none was chosen. Academy Ruins, Volrath's
/// Stronghold, The Unicomplex, Paramecia Coloniex, Monastery Messenger and Mend the Wilds print it.
pub fn put_first_target_on_top_of_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.put_into_library(&[card], LibraryPlace::Top);
    Ok(())
}

/// "You may put a land card from your hand onto the battlefield." (CR 608.2d, 305.4): an ability's whole effect. Any land card of the
/// hand may be chosen, or none; asked whenever the hand has a card (CR 400.2, `hand::may_put_onto_battlefield`). The land enters
/// untapped, and putting it there is not playing it, so no land play is used (the ruling on Walking Atlas, 2010-03-01). Burgeoning,
/// PuPu UFO, Skyshroud Ranger, Walking Atlas, Sakura-Tribe Scout, Llanowar Scout, Scaled Herbalist and Krosan Wayfarer print it.
pub fn may_put_a_land_from_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::hand::may_put_onto_battlefield(g, item.controller, item.object, |chars| chars.is(CardType::Land))?;
    Ok(())
}

/// "You may put a land card from your hand onto the battlefield tapped." (CR 608.2d, 110.5b), an ability's whole effect or its
/// last sentence: any land card of the hand may be chosen, or none; asked whenever the hand has a card, a land card or not
/// (CR 400.2, `hand::may_put_onto_battlefield`). Putting a land onto the
/// battlefield is not playing it, so it uses no land play and works after the turn's land drop (CR 305.4). Arboreal Grazer and
/// Nicanzil, Current Conductor print it alone; Lessons from Life, Embrace the Paradox and `draw_a_card_then_may_put_a_land_tapped`
/// after a draw.
pub fn may_put_a_land_from_hand_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::hand::may_put_onto_battlefield_tapped(g, item.controller, item.object, |g, c| g.chars(c).is(CardType::Land))?;
    Ok(())
}

/// "Draw a card, then you may put a land card from your hand onto the battlefield tapped" (CR 121.1, 608.2c, 608.2d,
/// 614.1c): the draw ends the sentence, so the card just drawn is in the hand to choose from and may be the one put; any
/// land card of the hand may be chosen, or none. Putting a land onto the battlefield is not playing it, so it uses no land
/// play (CR 305.4). Jefferies Tube and H.E.R.B.I.E. Scout Unit print it, and Insidious Fungus as one of its modes.
pub fn draw_a_card_then_may_put_a_land_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 1);
    g.end_sentence();
    may_put_a_land_from_hand_tapped(g, item)
}

/// "Target player draws N cards" (CR 121.1): the player the item targeted in `slot`, if the target is still legal (CR 608.2b).
/// Ancestral Recall (three), Flame of Anor and Ashling's Command (two) print it.
pub fn target_player_draws(g: &mut dyn Game, item: &StackItem, slot: usize, n: u32) {
    if let Some(player) = crate::targets::player(g, item, slot) {
        g.draw(player, n);
    }
}

/// "Target player draws `CARDS` cards" as a whole effect (CR 121.1, 608.2b): `target_player_draws` for the item's first target.
/// Ancestral Recall and Ancestral Vision (three), Deep Analysis, Inspiration and Lore Weaver (two) and Oona's Grace (one) print it.
pub fn first_target_player_draws<const CARDS: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_player_draws(g, item, 0, CARDS);
    Ok(())
}

/// "Target player draws `CARDS` cards and loses `LIFE` life" (CR 121.1, 119.3): both happen to the player the item targeted
/// in its first slot, if it is still a legal target (CR 608.2b), and the life is lost even when the library was empty (CR 121.4).
/// Decorum Dissertation, Reverent Howl and Sign in Blood print it, of two cards and 2 life, Vault Plunderer of one and 1.
pub fn target_player_draws_and_loses_life<const CARDS: u32, const LIFE: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.draw(player, CARDS);
        g.lose_life(player, LIFE);
    }
    Ok(())
}

/// "[Some] target players each draw `N` cards" (CR 121.1, 115.3): the targets still legal as it resolves draw, in turn order from the
/// active player (CR 121.2c). Gleaming Splendor and Huddle Up (two players, a card) and Jace, Memory Adept (any number, twenty) print it.
pub fn target_players_each_draw<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players = crate::targets::legal_players(g, item);
    let ordered: Vec<PlayerId> = g.state().apnap().filter(|p| players.contains(p)).collect();
    for player in ordered {
        g.draw(player, N);
    }
    Ok(())
}

/// "[Player] draws `draw` cards, then discards `discard` cards" (CR 121.1, 701.9, 608.2c): `player` draws, the draw is done, then
/// they choose that many cards of their hand, the drawn ones included, and discard them together (all of a smaller hand, nothing
/// asked of an empty one). Pull from Tomorrow draws X this way, Flow of Knowledge one for each Island.
pub fn player_draws_then_discards(g: &mut dyn Game, player: PlayerId, source: ObjectId, draw: u32, discard: u32) -> Result<(), Suspend> {
    g.draw(player, draw);
    // A draw replacement may change state without recording an event (CR 603.8, 608.2c).
    g.end_sentence();
    crate::discard_chosen(g, player, source, discard)?;
    Ok(())
}

/// "Target player draws `draw` cards, then discards `discard` cards": `player_draws_then_discards` for the player the item
/// targeted in `slot`, who does both and makes the choice; nothing happens once that target is illegal (CR 608.2b). Dack Fayden
/// and Prismari Command (two, two), Cephalid Coliseum (three, three), Wistful Thinking (two, four) and Whirlwind Technique (two,
/// one) print it.
pub fn target_player_draws_then_discards(g: &mut dyn Game, item: &StackItem, slot: usize, draw: u32, discard: u32) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, slot) else { return Ok(()) };
    player_draws_then_discards(g, player, item.object, draw, discard)
}

/// "Draw a card, then discard a card" (CR 121.1, 701.9): the controller draws, then chooses a card of their hand and
/// discards it. Currency Converter and Sphinx of False Conclusions print it.
pub fn loot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    loot_discarding(g, item.controller, item.object)?;
    Ok(())
}

/// "Draw DRAW cards, then discard DISCARD cards": `player_draws_then_discards` for the controller. Bazaar of Baghdad (two, three),
/// Thoughtflare (four, two), Galvanic Giant's Storm Reading (four, two), Faithless Looting (two, two) and Overlord of the Floodpits (two, one) print it.
pub fn draw_then_discard<const DRAW: u32, const DISCARD: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    player_draws_then_discards(g, item.controller, item.object, DRAW, DISCARD)
}

/// "Draw DRAW cards, then discard DISCARD cards at random" (CR 121.1, 701.9b, 608.2c): the controller draws, the draw is done,
/// then `DISCARD` cards of their hand are picked uniformly at random and discarded together (a smaller hand leaves whole, with no
/// random choice). Goblin Lore and Control of the Court (four, three) print it.
pub fn draw_then_discard_at_random<const DRAW: u32, const DISCARD: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, DRAW);
    // A draw replacement may change state without recording an event (CR 603.8, 608.2c).
    g.end_sentence();
    crate::discard_at_random(g, item.controller, DISCARD as usize);
    Ok(())
}

/// `loot` for an ability that goes on to ask about the card: the cards the discard actually discarded, wherever they went (a
/// graveyard, or exile by a madness replacement), none for an empty hand. Ninja's Blades loses the damaged player life equal to its mana value.
pub fn loot_discarding(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Vec<ObjectId>, Suspend> {
    loot_discarding_or_may(g, player, source, false)
}

/// `loot_discarding` for "draw a card, then you may discard a card" (CR 608.2d): the card discarded, none for one who declines. Narset
/// of the Ancient Way's reflexive ability is about that card.
pub fn loot_maybe_discarding(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<Vec<ObjectId>, Suspend> {
    loot_discarding_or_may(g, player, source, true)
}

/// `loot_discarding` for "draw a card, then you may discard a card" when `may` (CR 608.2d): declining is the empty answer to the
/// up-to-one choice.
fn loot_discarding_or_may(g: &mut dyn Game, player: PlayerId, source: ObjectId, may: bool) -> Result<Vec<ObjectId>, Suspend> {
    g.draw(player, 1);
    // A draw replacement may change state without recording an event (CR 603.8, 608.2c).
    g.end_sentence();
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = crate::choose::cards(g, player, source, Purpose::Discard, hand, 1, may)?;
    Ok(g.discard_together(&chosen))
}

/// "Draw a card, then discard a card. When you discard a nonland card this way, ..." (CR 603.12): the controller draws, then
/// discards a card they choose (CR 701.9, nothing asked of an empty hand), and `ability` - the card's reflexive ability - is put
/// on the stack only when a card discarded this way is a nonland card, judged by what it is where it went (CR 701.9c, an
/// unrevealed hidden-zone discard is undefined). Teo, Spirited Glider and Seven of Nine, Tertiary Adjunct print it.
pub fn loot_then_reflexive(g: &mut dyn Game, item: &StackItem, ability: AbilityRef) -> Result<(), Suspend> {
    loot_then_reflexive_discarding(g, item, ability, false)
}

/// `loot_then_reflexive` for "draw a card, then you may discard a card" (CR 608.2d): declining is the empty answer to the
/// up-to-one choice, and an empty hand offers none, so nothing triggers either way. Glacial Dragonhunt prints it.
pub fn loot_then_maybe_reflexive(g: &mut dyn Game, item: &StackItem, ability: AbilityRef) -> Result<(), Suspend> {
    loot_then_reflexive_discarding(g, item, ability, true)
}

fn loot_then_reflexive_discarding(g: &mut dyn Game, item: &StackItem, ability: AbilityRef, may: bool) -> Result<(), Suspend> {
    let you = item.controller;
    let discarded = loot_discarding_or_may(g, you, item.object, may)?;
    if discarded.iter().any(|&card| crate::hand::discarded_nonland_card(&*g, card)) {
        g.reflexive_trigger(item.object, you, ability, Target::None);
    }
    Ok(())
}

/// "[Player] discards any number of cards, then draws that many cards" (CR 701.9, 121.1): `player` chooses any number of cards of
/// their hand and discards them as one event, then draws as many as were discarded; nothing is asked of an empty hand and nothing
/// is drawn for no cards. Leave // Chance and Illuminate History discard and draw for their caster, Steal the Show for its target
/// player.
pub fn discard_any_number_then_draw(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(player)).to_vec();
    let cards = crate::choose::any_number_of(g, player, source, Purpose::Discard, "", hand.clone(), hand)?;
    if cards.is_empty() {
        return Ok(());
    }
    let discarded = g.discard_together(&cards);
    g.draw(player, discarded.len() as u32);
    Ok(())
}

/// "Discard up to `N` cards, then draw that many cards." The cards are discarded together (CR 701.9) and as many are drawn as were
/// discarded, so choosing none draws none. Daretti, Scrap Savant (two) and Jaya Ballard (three) print it.
pub fn discard_up_to_then_draw_that_many<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let rule = crate::select::cards(crate::select::up_to(N));
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::Discard, hand, rule)?;
    if chosen.is_empty() {
        return Ok(());
    }
    let discarded = g.discard_together(&chosen);
    g.draw(item.controller, discarded.len() as u32);
    Ok(())
}

/// "Each player draws" `n` cards, a number read as the ability resolves (CR 121.1, 121.2c, 608.2h): every player still in the game
/// draws them, in turn order from the active player. Folio of Fancies and Skyscribing (X) and Otherworld Atlas (its charge counters) print it, and
/// it is the body of `each_player_draws`.
pub fn each_player_draws_that_many(g: &mut dyn Game, n: u32) {
    for player in g.state().apnap().collect::<Vec<_>>() {
        g.draw(player, n);
    }
}

/// "Each player draws `N` cards" (CR 121.1, 121.2c): `each_player_draws_that_many` for a printed number. Winter, Misanthropic Guide
/// prints it for two.
pub fn each_player_draws<const N: u32>(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    each_player_draws_that_many(g, N);
    Ok(())
}

/// "Draw a card for each `KIND` counter on [this permanent]" (CR 121.1, 122.1): counted as the ability resolves. A source that has
/// left the battlefield - sacrificed to pay the ability's cost, or dead - is counted as it last existed there (CR 608.2h), and one
/// with no such counter draws nothing. Culling Dais and Barrin's Codex (sacrificed as the cost) and Marketback Walker (as it dies)
/// print it.
pub fn draw_for_each_counter_on_this<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::ALL[KIND]).max(0) as u32;
    draw(g, item, counters)
}

/// "Put a `KIND` counter on [this permanent], then draw a card for each `KIND` counter on it" (CR 122.1, 121.1, 608.2c): the counters
/// are counted after the new one is put, so the first time draws one card. A source that has left the battlefield gets no counter
/// and is counted as it last existed there (CR 608.2h). The One Ring (burden), Insight Engine (charge), Mind
/// Unbound (lore) and The Magic Mirror (knowledge) print it.
pub fn put_a_counter_on_this_then_draw_for_each<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_on_self::<KIND, 1>(g, item)?;
    draw_for_each_counter_on_this::<KIND>(g, item)
}

/// "Draw a card" and then "put a `KIND` counter on this permanent" (CR 121.1, 122.1, 608.2c): a source that has left the battlefield
/// gets no counter, and the card is drawn all the same. Arcane Spyglass and Uthros Research Craft (charge), Mirelurk
/// Queen and Sphinx of Magosi (+1/+1) print it.
pub fn draw_a_card_then_put_a_counter_on_this<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    draw(g, item, 1)?;
    counters_on_self::<KIND, 1>(g, item)
}

/// "Each player draws a card" (CR 121.1, 121.2c): `each_player_draws` for one. Faerie Mastermind and Geier Reach Sanitarium
/// print it.
pub fn each_player_draws_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_draws::<1>(g, item)
}

/// "You and target opponent each draw `n` cards" (CR 121.1, 121.2c): the ability's controller and the target player in slot `slot`
/// draw, in turn order from the active player, who is not always the controller (an ability can be activated on an opponent's
/// turn). With the target illegal the ability does not resolve (CR 608.2b), so the controller draws nothing either. Loran of
/// the Third Path and Joined Researchers' Secret Rendezvous print it.
pub fn you_and_target_player_each_draw(g: &mut dyn Game, item: &StackItem, slot: usize, n: u32) {
    let Some(target) = crate::targets::player(g, item, slot) else { return };
    you_and_player_each_draw(g, item.controller, target, n);
}

/// "You and target opponent each draw `N` cards" as the whole effect of a spell or ability: `you_and_target_player_each_draw` of the
/// player in the first target slot. Loran of the Third Path, Farsight Adept and Splinter, Aging Champion (1), Commander William
/// Riker, Love Song of Night and Day and Unification's third chapter (2) and Joined Researchers' Secret Rendezvous (3) print it.
pub fn you_and_first_target_player_each_draw<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    you_and_target_player_each_draw(g, item, 0, N);
    Ok(())
}

/// "You and that player each draw `n` cards" (CR 121.2c): `you` and `other`, in turn order from the active player, who may be
/// either of them or neither. Alms Collector and Yume, Chronicler of Valor print it of a player who is no target.
pub fn you_and_player_each_draw(g: &mut dyn Game, you: PlayerId, other: PlayerId, n: u32) {
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == you || p == other).collect();
    for player in players {
        g.draw(player, n);
    }
}

/// "You and that player each draw `n` cards" (CR 121.1, 121.2c, 608.2c): the ability's controller and the player the trigger is
/// about (`StackItem::subject`), in turn order from the active player, who is not always the controller. When both are one
/// player, that player draws twice (Diviner Spirit's ruling). Black Widow, Intel Expert prints it for two cards;
/// `you_and_that_player_each_draw_that_many` is the count of the damage.
pub fn you_and_that_player_each_draw(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    let Some(that_player) = item.subject.player() else { return Ok(()) };
    if that_player == item.controller {
        g.draw(that_player, 2 * n);
        return Ok(());
    }
    let players: Vec<PlayerId> = g.state().apnap().filter(|&p| p == item.controller || p == that_player).collect();
    for player in players {
        g.draw(player, n);
    }
    Ok(())
}

/// "You and that player each draw that many cards" (CR 121.1, 121.2c, 608.2c): `you_and_that_player_each_draw` for as many as the
/// damage the trigger's event dealt (`matched_damage_amount`). Xyris, the Writhing Storm, Sergeant John Benton and Diviner
/// Spirit print it.
pub fn you_and_that_player_each_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    you_and_that_player_each_draw(g, item, item.matched_damage_amount())
}

/// "You may discard a card. If you do, draw `n` cards" (CR 701.9, 121.1): the controller chooses a card of their hand to
/// discard or none; the draw follows a card that was actually discarded, and nothing is asked of an empty hand. Melded
/// Moxite and Bitter Reunion draw two, Giott, King of the Dwarves and Lorehold, the Historian draw one.
pub fn may_discard_to_draw(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    if may_discard_a_card(g, item)? {
        g.draw(item.controller, n);
    }
    Ok(())
}

/// "You may put a card from your hand on the bottom of your library. If you do, draw a card" (CR 401.4, 121.1): the card is
/// chosen as the effect resolves, so an empty hand is asked nothing; the draw follows the choice to put one there, whatever
/// became of it (CR 118.12: a commander put into the command zone instead, CR 903.9b, still draws). Volcanic Spite and Manhole
/// Missile print it after their damage.
pub fn may_put_a_card_from_hand_on_the_bottom_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::PutOnBottom, hand, crate::select::cards(crate::select::up_to(1)))?;
    if !chosen.is_empty() {
        g.put_into_library(&chosen, LibraryPlace::Bottom);
        g.draw(item.controller, 1);
    }
    Ok(())
}

/// "You may discard a card" (CR 701.9): the controller chooses a card of their hand to discard or none, as the ability
/// resolves and not as a cost, so nothing is asked of an empty hand. Whether a card was discarded, for the "if you do" or the
/// reflexive "when you do" (CR 603.12) that follows: a card chosen that its owner can't be made to discard stays (CR 101.2),
/// and then nothing was done. `may_discard_to_draw`, Inti, Seneschal of the Sun and Awaken the Honored Dead use it.
pub fn may_discard_a_card(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let hand = g.state().zone(Zone::hand(item.controller)).to_vec();
    let Some(&card) = crate::choose::cards(g, item.controller, item.object, Purpose::Discard, hand, 1, true)?.first() else { return Ok(false) };
    Ok(!g.discard_together(&[card]).is_empty())
}

/// "You may discard a [kind of] card" (CR 701.9): the player chooses, as the effect resolves and not as a cost (CR 608.2d), up to
/// what `rule` allows of the cards of their hand, or none (asked whenever the hand has a card). Returns whether a
/// card was discarded, for the reflexive "when you do" (CR 603.12) that follows: a card chosen that its owner can't be made to
/// discard stays (CR 101.2), and then nothing was done. Dokuchi Silencer (a creature card) and Hypothesizzle (a nonland card) print it.
pub fn may_discard(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection) -> Result<bool, Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = crate::choose::select(g, player, source, Purpose::Discard, hand, rule)?;
    if chosen.is_empty() {
        return Ok(false);
    }
    Ok(!g.discard_together(&chosen).is_empty())
}

/// "Sacrifice any number of lands" (CR 701.21a, 608.2d): the controller chooses, as the effect resolves and not as a cost, any number
/// of the lands they control, none included, and they are sacrificed together. How many were actually sacrificed, a merged permanent
/// once (CR 731.2) and not the cards it became, for "that many" (CR 608.2c); the instruction is ended, so what follows sees them gone.
/// Scapeshift and Genesis Device (through `sacrifice_any_number_of_lands_for_lands`) and Mana Seism print it.
pub fn sacrifice_any_number_of_lands(g: &mut dyn Game, you: PlayerId, source: ObjectId) -> Result<u32, Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(you).into_iter().filter(|&p| g.chars(p).is(CardType::Land)).collect();
    let chosen = crate::choose::select(g, you, source, Purpose::Sacrifice, lands, crate::select::land_cards(crate::select::ANY_NUMBER))?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    Ok(sacrificed)
}

/// "Sacrifice any number of lands, then search your library for up to that many land cards, put them onto the battlefield
/// tapped, then shuffle" (CR 701.21a, 608.2c-d, 701.23b). The number found is the number actually sacrificed; the search and
/// shuffle still happen when the player sacrifices none. Scapeshift and Genesis Device print it.
pub fn sacrifice_any_number_of_lands_for_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let sacrificed = sacrifice_any_number_of_lands(g, you, item.object)?;
    crate::library::find_to_battlefield(g, you, item.object, crate::select::land_cards(crate::select::up_to(sacrificed)), true)?;
    Ok(())
}

/// "Sacrifice any number of artifacts, enchantments, and/or tokens" (CR 701.21a, 608.2d): the controller chooses, as the effect resolves
/// and not as a cost, any number of the permanents they control that are an artifact, an enchantment or a token, none included, and they
/// are sacrificed together. How many were actually sacrificed, a merged permanent once (CR 731.2), for "that many" (CR 608.2c); the
/// sentence is ended, so what follows sees them gone. Lich-Knights' Conquest and Malevolent Witchkite print it.
pub fn sacrifice_any_number_of_artifacts_enchantments_and_tokens(g: &mut dyn Game, you: PlayerId, source: ObjectId) -> Result<u32, Suspend> {
    let permanents = g.permanents_of(you);
    let rule = Selection::of(crate::select::ANY_NUMBER, &[crate::select::ARTIFACT_ENCHANTMENT_OR_TOKEN]).called("artifact, enchantment, or token");
    let chosen = crate::choose::select(g, you, source, Purpose::Sacrifice, permanents, rule)?;
    let sacrificed = g.sacrifice(you, &chosen).count();
    g.end_sentence();
    Ok(sacrificed)
}

/// "You may sacrifice a [quality]" (CR 701.21a): the player chooses, as the effect resolves and not as a cost (CR 608.2d), up to
/// what `rule` allows of their permanents, or none. The engine offers only what the player controls and can sacrifice (CR 101.2),
/// and nothing is asked when none qualifies. Returns what was actually sacrificed, so "if you do" and "when you do" (CR 608.2c,
/// 603.12) are a non-empty check. Tenured Tethermage (a land), Way of the Deathbringer and Grist, the Hunger Tide (a creature), Winter,
/// Tormented Loner (a creature or planeswalker), Entrust the Spark (a planeswalker) and Witherbloom Charm (a permanent) print it.
pub fn may_sacrifice(g: &mut dyn Game, player: PlayerId, source: ObjectId, rule: Selection) -> Result<LeftBattlefield, Suspend> {
    let permanents = g.permanents_of(player);
    let chosen = crate::choose::select(g, player, source, Purpose::Sacrifice, permanents, rule)?;
    if chosen.is_empty() {
        return Ok(LeftBattlefield::default());
    }
    Ok(g.sacrifice(player, &chosen))
}

/// "You may sacrifice another creature. If you do, draw a card." (CR 701.21a, 608.2d) as an ability's whole effect: declining is the
/// empty answer to an up-to-one choice, nobody is asked with no other creature, and the card is drawn only for a creature actually
/// sacrificed. Sephiroth, Fabled SOLDIER and Echo of Death's Wail print it.
pub fn may_sacrifice_another_creature_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let another_creature = crate::select::another_creature_permanents(crate::select::up_to(1));
    if !may_sacrifice(g, item.controller, item.object, another_creature)?.is_empty() {
        g.draw(item.controller, 1);
    }
    Ok(())
}

/// "You may sacrifice [a permanent of a type] or discard [a kind of] card" (CR 608.2c-d, 701.9, 701.21): the player chooses as
/// the effect resolves which of the two to do, or neither; the sacrifice is one permanent of `sacrifice`'s type they control,
/// the discard one card `discard` allows of their hand. The sacrifice is offered only with such a permanent (the battlefield
/// is public), the discard whenever the hand has a card: offered only with a card of the kind, it would tell the other seats
/// the hand holds one (CR 400.2), so with none, discarding takes nothing and is the same as neither. Nothing is asked with
/// neither offered. Returns whether the sacrifice or the discard
/// actually happened, for the "if you do" or reflexive "when you do" (CR 608.2c, 603.12) that follows. The options are the
/// `labels` of the card whose text this is (`StackItem::ability`; a copy's source is another card, CR 707.2), in the order "Sacrifice ...", "Discard ...", "Neither". Chandra, Spark Hunter, Vision of Love and Kun Lun
/// Warrior (an artifact, a card), Bullseye, Death Dealer (an artifact, a nonland card) and Highway Robbery (a land, a card)
/// print it.
pub fn may_sacrifice_or_discard(g: &mut dyn Game, item: &StackItem, sacrifice: CardType, discard: Selection) -> Result<bool, Suspend> {
    let (player, source) = (item.controller, item.object);
    const SACRIFICE: u8 = 0;
    const DISCARD: u8 = 1;
    const NEITHER: u8 = 2;
    // A permanent that can't be sacrificed is nothing to do it with (CR 101.2: the option can't be taken).
    let permanents: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(sacrifice) && g.can_sacrifice(player, id)).collect();
    // One card of the kind, or none when the hand has none to give.
    let rule = discard.taking(crate::select::as_many_as_can(1));
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let mut options = Vec::new();
    if !permanents.is_empty() {
        options.push(SACRIFICE);
    }
    if !hand.is_empty() {
        options.push(DISCARD);
    }
    if options.is_empty() {
        return Ok(false);
    }
    options.push(NEITHER);
    let card = item.ability.card;
    let labels = options.iter().map(|&i| Label::Card(card, i)).collect();
    Ok(match options[crate::choose::one_of(g, player, source, labels)? as usize] {
        SACRIFICE => {
            let chosen = crate::choose::cards(g, player, source, Purpose::Sacrifice, permanents, 1, false)?;
            !g.sacrifice(player, &chosen).is_empty()
        }
        DISCARD => {
            let chosen = crate::choose::select(g, player, source, Purpose::Discard, hand, rule)?;
            !g.discard_together(&chosen).is_empty()
        }
        _ => false,
    })
}

/// "You may sacrifice [a permanent of a type] or discard a card. If you do, draw `n` cards" (CR 608.2c-d, 701.9, 701.21):
/// `may_sacrifice_or_discard` for any card, then the cards are drawn only if it happened. Chandra, Spark Hunter and Kun Lun
/// Warrior (an artifact, one card), Vision of Love (an artifact, two) and Highway Robbery (a land, two) print it.
pub fn may_sacrifice_or_discard_to_draw(g: &mut dyn Game, item: &StackItem, sacrifice: CardType, n: u32) -> Result<(), Suspend> {
    if may_sacrifice_or_discard(g, item, sacrifice, crate::select::CARD)? {
        g.draw(item.controller, n);
    }
    Ok(())
}

/// "Discard a card, then draw N cards" (CR 701.9, 121.1): the controller chooses a card of their hand and discards it (nothing is
/// asked of an empty hand), then draws, whether or not they discarded. Fear of Missing Out (one card) and Case of the Crimson
/// Pulse (two) print it.
pub fn discard_then_draw(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    crate::discard_chosen(g, item.controller, item.object, 1)?;
    g.draw(item.controller, n);
    Ok(())
}

/// "Discard your hand, then draw N cards" (CR 701.9, 121.1): the whole hand goes at once with no choice, then the draw
/// happens whatever the hand was. Anjes Ravager (three cards) and Case of the Crimson Pulse (two) print it.
pub fn discard_hand_then_draw(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    g.discard_hand(item.controller);
    g.draw(item.controller, n);
    Ok(())
}

/// "Discard all the cards in your hand, then draw that many cards" (CR 701.9a, 121.1), with PLUS more cards for a card that
/// prints "plus one": the number is the cards that left the hand, counted as the discard happens, so an empty hand draws only
/// the PLUS. Tolarian Winds (none more) and Heartwarming Redemption (one more) print it.
pub fn discard_hand_then_draw_that_many<const PLUS: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let discarded = g.discard_hand(item.controller).len() as u32;
    g.draw(item.controller, discarded + PLUS);
    Ok(())
}

/// "[Player] discards all the cards in their hand, then draws that many cards" (CR 701.9a, 121.1) for a player other than the
/// ability's controller: the whole hand goes at once with no choice, and the same player draws as many as left it (an empty hand
/// draws none). Robber Fly (the defending player) prints it, and Barbed Shocker and Shocker through
/// `that_player_discards_hand_then_draws_that_many`.
pub fn player_discards_hand_then_draws_that_many(g: &mut dyn Game, player: PlayerId) {
    let discarded = g.discard_hand(player).len() as u32;
    g.draw(player, discarded);
}

/// "That player discards all the cards in their hand, then draws that many cards" (CR 701.9a, 121.1): the player the trigger is
/// about (`Fired::about`). Barbed Shocker and Shocker (the player dealt damage) print it.
pub fn that_player_discards_hand_then_draws_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        player_discards_hand_then_draws_that_many(g, player);
    }
    Ok(())
}

/// "You may discard your hand" (CR 608.2c-d, 701.9): its controller is asked as the ability resolves, and their whole hand
/// goes at once if they accept. An empty hand may be discarded too, and that counts as having done it.
///
/// Says how many cards were discarded, for a "draw a card for each card discarded this way" (CR 121.1) - which is settled
/// before any card is drawn - or `None` when the player declined. Narset, Jeskai Waymaster, Vaultguard Trooper, Phyrexian
/// Dragon Engine, Jackdaw and U.S.S. Enterprise-C, Time-Tossed print it.
pub fn may_discard_hand(g: &mut dyn Game, item: &StackItem, question: &'static Question) -> Result<Option<u32>, Suspend> {
    let player = item.controller;
    if !ask_may(g, player, item.object, Purpose::Ask(question))? {
        return Ok(None);
    }
    Ok(Some(g.discard_hand(player).len() as u32))
}

const MAY_DISCARD_HAND_TO_DRAW_THAT_MANY: Question =
    Question::new("Discard", "discard your hand?", "If you do, draw a card for each card discarded this way", "Discard, then draw", "Keep your hand");

/// "You may discard your hand [all the cards in your hand]. If you do, draw a card for each card discarded this way [that many
/// cards]" (CR 608.2c-d, 701.9, 121.1): asked as the ability resolves; the whole hand goes at once, and how many cards that was is
/// counted before any is drawn. U.S.S. Enterprise-C, Time-Tossed and Forgotten Creation print it.
pub fn may_discard_hand_then_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(discarded) = may_discard_hand(g, item, &MAY_DISCARD_HAND_TO_DRAW_THAT_MANY)? {
        g.draw(item.controller, discarded);
    }
    Ok(())
}

/// "Each player discards their hand" (CR 701.9a, 101.4): every player, in turn order from the active player, has their whole hand
/// discarded together; nobody is asked, a whole hand leaving nothing to choose, and an empty hand discards nothing. Mindslicer
/// and Sire of Insanity print it.
pub fn each_player_discards_their_hand(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let hands: Vec<ObjectId> = players.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    g.discard_together(&hands);
    Ok(())
}

/// "Each player discards their hand, then draws seven cards": every player, in turn order from the active player
/// (CR 101.4), discards together and then draws; nobody is asked, a whole hand leaving nothing to choose. Wheel of Fortune
/// and Reforge the Soul print it.
pub fn each_player_discards_hand_then_draws_seven(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    players_discard_hands_then_draw_seven(g, &players);
    Ok(())
}

/// "Put the cards in your hand on the bottom of your library in any order, then draw that many cards" (CR 401.4, 121.2a): `player`
/// orders their whole hand (nobody else is asked, nothing is revealed: CR 400.2), the cards move together to the bottom, and "that
/// many" is how many moved, a commander put into the command zone instead (CR 903.9b) among them (`moved_this_way`). An empty hand
/// draws none (so does a player who left the game, whose cards left with them, CR 800.4a), and a library that had fewer cards than
/// the hand held draws the cards just put there. Teferi's Puzzle Box (each draw step) and Mindmoil (each spell cast) print it.
pub fn hand_to_library_bottom_then_draw(g: &mut dyn Game, player: PlayerId, source: ObjectId) -> Result<(), Suspend> {
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    let order = crate::library::ask_library_order(g, player, source, &hand, DestinationKind::LibraryBottom)?;
    let moved = moved_this_way(g, &order, |g| {
        g.put_into_library(&order, LibraryPlace::Bottom);
    });
    g.draw(player, moved.len() as u32);
    Ok(())
}

/// The discard-and-draw of the wheel for the given `players` (listed in turn order from the active player, CR 101.4): their
/// hands go together (CR 701.9a), then each draws seven in that order (CR 121.2c). Wheel of Fortune and Reforge the Soul pass
/// every player, Arc of Fortune those who chose it, Wheel and Deal the opponents it targeted.
pub fn players_discard_hands_then_draw_seven(g: &mut dyn Game, players: &[PlayerId]) {
    players_discard_hands_then_draw(g, players, 7);
}

fn players_discard_hands_then_draw(g: &mut dyn Game, players: &[PlayerId], count: u32) {
    let hands: Vec<ObjectId> = players.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    g.discard_together(&hands);
    for &p in players {
        g.draw(p, count);
    }
}

const WHEEL: Question = Question::new(
    "DiscardHandToDrawSeven",
    "discard your hand and draw seven cards?",
    "You may discard even an empty hand",
    "Discard hand, draw seven",
    "Keep hand",
)
.no_default();

/// "Each player may discard their hand and draw seven cards." Choices are made in APNAP order before the simultaneous
/// discards (CR 101.4, 701.9a); the consenting players then draw in APNAP order (CR 121.2c). A player who can't draw seven
/// cards is not offered the choice (CR 121.2b). Arc of Fortune and Raphael's Technique print it.
pub fn each_player_may_discard_hand_and_draw_seven(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_may_discard_hand_and_draw(g, item, 7, &WHEEL)?;
    Ok(())
}

const WHEEL_OF_FIVE: Question = Question::new(
    "DiscardHandToDrawFive",
    "discard your hand and draw five cards?",
    "You may discard even an empty hand",
    "Discard hand, draw five",
    "Keep hand",
)
.no_default();

/// "Each player may discard their hand and draw five cards" (CR 101.4, 701.9a, 121.2c): `each_player_may_discard_hand_and_draw_seven`
/// for five. The players who did, in APNAP order, for "each opponent who discarded their hand this way" - one whose hand was empty
/// among them. Snort and Will of the Jeskai print it.
pub fn each_player_may_discard_hand_and_draw_five(g: &mut dyn Game, item: &StackItem) -> Result<Vec<PlayerId>, Suspend> {
    each_player_may_discard_hand_and_draw(g, item, 5, &WHEEL_OF_FIVE)
}

fn each_player_may_discard_hand_and_draw(g: &mut dyn Game, item: &StackItem, count: u32, question: &'static Question) -> Result<Vec<PlayerId>, Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut willing = Vec::new();
    crate::players::each_in_turn(g, &players, |g, player| {
        if !g.cant_draw(player, count) && ask_may(g, player, item.object, Purpose::Ask(question))? {
            willing.push(player);
        }
        Ok(())
    })?;
    players_discard_hands_then_draw(g, &willing, count);
    Ok(willing)
}

/// "Target player gains N life" (CR 119.3, 608.2b): the first targeted player gains N life if still legal. Healing Salve,
/// Kenrith, the Returned King and Titan of Industry print it.
pub fn target_player_gains<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_player_gains_life(g, item, N)
}

/// "You gain X life" (CR 107.3a, 119.3): the X announced for the spell or ability, whichever cost was paid. Nourishing Shoal and
/// Oracle of Nectars print it.
pub fn gain_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_life(g, item, item.x as i32)
}

/// "Target player gains X life": Alabaster Potion and Stream of Life (also prepared by Infirmary Healer).
pub fn target_player_gains_x_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.gain_life(player, item.x.min(i32::MAX as u32) as i32);
    }
    Ok(())
}

/// "You gain `N` life for each `KIND` counter on [this permanent]" (CR 119.3, 122.1): counted as the ability resolves, a source that
/// has left the battlefield as it last existed there (CR 608.2h). `KIND` is the counter's place in `CounterKind::ALL`. Arctic Nishoba
/// (2, as it dies) and Revered Unicorn (1, as it leaves) print it with age counters.
pub fn gain_life_for_each_counter_on_this<const KIND: usize, const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::ALL[KIND]).max(0);
    gain_life(g, item, N * counters)
}

/// "You lose `N` life for each `KIND` counter on [this permanent]" (CR 119.3, 122.1): counted as
/// `gain_life_for_each_counter_on_this` counts them. Krovikan Whispers and Phyrexian Etchings print it with age counters, as they are
/// put into a graveyard from the battlefield.
pub fn lose_life_for_each_counter_on_this<const KIND: usize, const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::ALL[KIND]).max(0);
    g.lose_life(item.controller, N * counters);
    Ok(())
}

/// "When this creature dies, you gain N life" (CR 700.4, 603.10a, 119.3).
/// Onulet and Haywire Mite use this death trigger.
pub const fn dies_gain_life<const N: i32>(text: &'static str) -> AbilityDef {
    triggered(crate::triggers::THIS_DIES, gain_life_amount::<N>, text)
}

/// "You gain life equal to its power" (CR 119.3, 608.2h, 113.7a): the power the object had as the ability resolves, or as it
/// last was on the battlefield when it has left; a power of 0 or less gains nothing (CR 107.1b). Sunscourge Champion's enters
/// trigger and the death triggers of Willow Geist, Bottle Golems and Conclave Mentor print it.
pub fn gain_life_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let life = crate::targets::power_or_last_known(g, item.object).max(0);
    gain_life(g, item, life)
}

/// "Whenever this creature attacks, you gain N life" (CR 508.1m, 603.2, 119.3). Shopkeeper's Bane and Herald of Faith print
/// two; Teacher's Pest and the Equipment and spell that grant it print one.
pub const fn attacks_gain_life<const N: i32>(text: &'static str) -> AbilityDef {
    triggered(crate::triggers::THIS_ATTACKS, gain_life_amount::<N>, text)
}

/// "Each player may draw up to two cards. For each card less than two a player draws this way, that player gains 2 life." (CR
/// 101.4, 121.2c, 119.3): every player in turn order chooses how many, from none to two, before anyone draws; then they draw in that
/// order, and then the players who drew fewer than two gain the life together. What counts is the cards really drawn, as
/// `history::drew_since` has it: a draw replaced by something else drew no card (CR 614.6), and one replaced by drawing more counts
/// them all. Truce and Temporary Truce print it.
pub fn each_player_may_draw_up_to_two_then_gains_two_for_each_card_short(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut draws = Vec::new();
    crate::players::each_in_turn(g, &everyone, |g, player| {
        draws.push((player, how_many_to_draw_up_to(g, player, item.object, 2)?));
        Ok(())
    })?;
    let before = g.history().head() as usize;
    for (player, n) in draws {
        g.draw(player, n);
    }
    g.end_sentence();
    let gains: Vec<Together> = everyone
        .into_iter()
        .map(|player| (player, g.history().all()[before..].iter().filter(|r| matches!(r.event, Event::Drew { player: p, .. } if p == player)).count()))
        .filter(|&(_, drawn)| drawn < 2)
        .map(|(player, drawn)| Together::Life { player, amount: 2 * (2 - drawn as i32) })
        .collect();
    g.together(&gains);
    Ok(())
}

/// "You gain N life" as an effect function (CR 119.3), for abilities that do nothing else. Onulet and Haywire Mite gain it when
/// they die, Shopkeeper's Bane when it attacks, Cautious Survivor at the beginning of your second main phase.
pub fn gain_life_amount<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_life(g, item, N)
}

/// "You lose N life" as an effect function (CR 119.3), for abilities that do nothing else: the ability's controller, who is "you" even
/// when the source has died or changed hands. Foul Imp and Eviscerator lose it when they enter, Treacherous Vampire and Treacherous
/// Werewolf when they die, Embargo and Herald of Torment at the beginning of your upkeep.
pub fn you_lose_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, N);
    Ok(())
}

/// "You gain N life" (CR 119.3). Zuran Orb and Inventor's Fair print it (two and one).
pub fn gain_life(g: &mut dyn Game, item: &StackItem, n: i32) -> Result<(), Suspend> {
    g.gain_life(item.controller, n);
    Ok(())
}

/// "Exile up to one target card from a graveyard. You gain N life" (CR 701.13, 119.3): the life is gained even when no target was
/// chosen; a chosen target that is illegal as it resolves ends the whole ability first (CR 608.2b). Commander Raffi Musiker
/// (two) and Wreck Remover (one) print it.
pub fn exile_target_card_and_gain_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::exile_target(g, item, 0);
    gain_life(g, item, N)
}

/// "You gain life equal to the number of differently named lands you control" (CR 201.2a, 608.2c): counted as the
/// ability resolves, two lands with the same name counting once. Species 8472 and Christine Chapel, Combat Medic print
/// it, both on "when this creature enters".
pub fn gain_life_for_differently_named_lands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let n = crate::lands::differently_named_lands(g, item.controller) as i32;
    gain_life(g, item, n)
}

/// "You gain N life for each creature you control" (CR 119.3, 608.2c): counted as the ability resolves, so the creature that has
/// the ability counts only if it is still on the battlefield. Angel of Renewal and Dwarven Priest print it.
pub fn gain_life_per_creature_you_control<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = crate::creatures_you_control(g, item.controller) as i32;
    gain_life(g, item, N * creatures)
}

/// "You gain N life for each other creature you control" (CR 119.3, 608.2c): the ability's own source is not counted, on the
/// battlefield or not. Speakeasy Server and Goldnight Redeemer print it.
pub fn gain_life_per_other_creature_you_control<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let others = crate::creatures_you_control_except(g, item.controller, item.object) as i32;
    gain_life(g, item, N * others)
}

/// "Target player's life total becomes N" (CR 119.5): the target gains or loses the difference, so a player who can't gain life
/// keeps a total below N (CR 119.7), and one who can't lose life a total above it (CR 119.8). A target that is no longer legal
/// changes nothing. Blessed Wind (20) and Magister Sphinx (10) print it.
pub fn target_player_life_total_becomes<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.target(0).player() else { return Ok(()) };
    g.set_life_total(player, N);
    Ok(())
}

/// "You gain life equal to its toughness" (CR 119.3, 608.2h) as a triggered ability's callback: the toughness of the trigger's
/// subject (`StackItem::subject`, a permanent that entered or a creature that died) as the layers make it, or as it last
/// existed on the battlefield if it has left. A permanent that is not a creature as the ability resolves has no toughness (CR 208.3) and
/// gains nothing; neither does a toughness not above zero. South Wind Avatar ("that creature died") and Righteous Valkyrie
/// ("that creature entered") print it.
pub fn gain_life_equal_to_subject_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    gain_life_equal_to_toughness_of(g, item.controller, creature)
}

/// "You gain life equal to its toughness" (CR 119.3, 608.2h) for one creature, named by what the ability resolves with (a creature that died, one that entered, one that was
/// sacrificed as a cost or by the effect): its toughness as the layers make it, or as it last existed on the battlefield if it has left. A permanent that is not a creature has no
/// toughness (CR 208.3) and gains nothing; neither does a toughness not above zero. `gain_life_equal_to_subject_toughness` (the trigger's
/// subject), Tribute to Hunger (the creature the opponent sacrificed) and Condemn (`player` is that creature's controller) use it.
pub fn gain_life_equal_to_toughness_of(g: &mut dyn Game, player: PlayerId, creature: ObjectId) -> Result<(), Suspend> {
    let chars = g.chars(creature);
    if !chars.is(CardType::Creature) {
        return Ok(());
    }
    g.gain_life(player, i32::from(chars.toughness.unwrap_or_default()).max(0));
    Ok(())
}

/// "You gain 3 life" as an ability's callback: the Food ability "{2}, {T}, Sacrifice this permanent: You gain 3 life." (CR 111.10b)
/// of the Food token, Ygra, Eater of All's creatures, Nutrient Block and Spicy Oatmeal Pizza.
pub fn gain_three_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_life(g, item, 3)
}

/// "You gain that much life" as a triggered ability (CR 119.3): the amount the trigger carries in `data[0]`. Bloodthirsty
/// Conqueror (life lost) prints it. Damage uses gain_matched_damage_life instead.
pub fn gain_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_life(g, item, item.data[0] as i32)
}

/// "Target opponent loses that much life" as a triggered ability (CR 119.3): the player targeted in slot 0 loses the amount the
/// trigger carries in `data[0]`, what the event gained when it triggered (CR 603.10); with its target gone it does nothing
/// (CR 608.2b). Enduring Tenacity and the Professor Dellian Fel emblem print it after "Whenever you gain life".
pub fn target_opponent_loses_that_much_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(opponent) = crate::targets::player(g, item, 0) {
        g.lose_life(opponent, item.data[0] as i32);
    }
    Ok(())
}

/// "{cost}: Target creature gets +`P`/+`T` for as long as this artifact remains tapped" (CR 611.2a, 608.2b): the creature the
/// resolving ability targeted in slot 0, if it is still a legal target. Ashnod's Battle Gear (+2/-2) and Tawnos's Weaponry
/// (+1/+1) print it.
pub fn target_creature_gets_while_source_tapped<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| g.add_effect(item.object, creature, EffectKind::Pump(P, T), Duration::WhileSourceTapped));
    Ok(())
}

/// "You gain 1 life for each attacking creature" and "you gain life equal to the number of attacking creatures" (CR 119.3, 508.1k,
/// 608.2h): every creature attacking as the ability resolves (`attacking_creatures`), so one that has left combat since the trigger
/// is not counted, and one that came in attacking is, though no attack was declared for it (the 2017-11-17 Path of Bravery ruling).
/// Orim's Prayer and Path of Bravery print it.
pub fn gain_life_for_each_attacking_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let attackers = crate::attacking_creatures(g) as i32;
    g.gain_life(item.controller, attackers);
    Ok(())
}

/// Gain the bounded quantity frozen by `.damage_amount()` from the matched
/// damage events. This has no legacy `data[0]` fallback.
pub fn gain_matched_damage_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.gain_life(item.controller, item.matched_damage_amount() as i32);
    Ok(())
}

/// "Until end of turn, target creature gains [ability]" as a spell's whole effect (CR 611.2a, 613.1f): the ability is the card's delayed
/// ability 0, and the creature is its source, so a {T} in its cost is subject to summoning sickness (CR 302.6). Banishing Knack,
/// Martyrdom and Retraction Helix print it.
pub fn first_target_gains_first_delayed_ability_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let this = g.obj(item.object).card;
    g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
    Ok(())
}

/// "You gain 1 life" as a triggered or activated ability. Koth of the Homestead and Medic's Kitesail use this callback.
pub fn gain_one_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_life(g, item, 1)
}

/// "You may gain 1 life" (CR 608.2d, 119.3): asked of the ability's controller as it resolves. Judge of Currents, Soul's Attendant
/// and Thoughtleech print it.
pub fn may_gain_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const ASK: Question = Question::new("GainLife", "gain 1 life?", "", "Gain 1 life", "Don't gain life").amount(1);
    may_gain_life(g, item, &ASK, 1)
}

/// "You may gain N life" (CR 608.2d, 119.3): asked of the ability's controller as it resolves, and gained only on a yes. `ask` is
/// the card's own question ("gain 5 life?"), which names the number. Fangren Marauder, Shattered Angel and Savra, Queen of the
/// Golgari print it (five, three and two).
pub fn may_gain_life(g: &mut dyn Game, item: &StackItem, ask: &'static Question, n: i32) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(ask))? {
        g.gain_life(item.controller, n);
    }
    Ok(())
}

/// "You may gain `N` life" (CR 119.3, 608.2d) with the number printed on the card, asked of the ability's controller as it resolves
/// and only of one who can gain life (CR 119.7). Centaur Safeguard, Goldenglow Moth, Mycoid Shepherd and Perimeter Captain print it;
/// `may_gain_1_life` is the one of 1, with a question of its own.
pub fn may_gain_life_amount<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.can_gain_life(item.controller) && ask_may(g, item.controller, item.object, Purpose::Optional)? {
        gain_life(g, item, N)?;
    }
    Ok(())
}

/// "`player` loses half their life, rounded up" (CR 107.1a, 119.3): their life total as this is done. A life total of zero or
/// less has no half to lose. Unstoppable Slasher and Dark Leo & Shredder print it for the player they damaged. The life
/// actually lost, for "you gain life equal to the life lost this way" (Shard of the Nightbringer).
pub fn lose_half_their_life(g: &mut dyn Game, player: PlayerId) -> i32 {
    each_loses_half_their_life(g, &[player])
}

/// `lose_half_their_life` for each of `players`, together: every half is of the life its player has before any is lost (CR 101.4).
/// Betor, Kin to All (each opponent) and Skull Storm (each opponent who can't sacrifice a creature) print it.
pub fn each_loses_half_their_life(g: &mut dyn Game, players: &[PlayerId]) -> i32 {
    let losses: Vec<(PlayerId, i32)> = players.iter().map(|&p| (p, (g.state().player(p).life.max(0) + 1) / 2)).collect();
    g.lose_life_together(&losses)
}

/// "They lose half their life, rounded up" of a trigger whose subject is the damaged player (see `lose_half_their_life`):
/// Unstoppable Slasher's whole ability, and Grievous Wound's.
pub fn subject_player_loses_half_their_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        lose_half_their_life(g, player);
    }
    Ok(())
}

/// "Each opponent loses life equal to the life that player lost this turn" (CR 119.3, 608.2h): Archfiend of Despair and Gul Dukat, Colonial Prefect read all losses before losing them together (CR 101.4); returns the actual loss.
pub fn each_opponent_loses_life_lost_this_turn(g: &mut dyn Game, player: PlayerId) -> i32 {
    let losses: Vec<_> = g.state().opponents(player).map(|opponent| (opponent, g.history().life_lost(opponent) as i32)).collect();
    g.lose_life_together(&losses)
}

/// "Each opponent loses 1 life for each creature card in their graveyard" (CR 119.3, 404.1, 101.4): each opponent's own creature
/// cards are counted as the ability resolves, and the losses happen together. One Ring to Rule Them All and Origin of Black Widow
/// print it.
pub fn each_opponent_loses_life_for_each_creature_card_in_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let losses: Vec<(PlayerId, i32)> = opponents.into_iter().map(|p| (p, crate::creature_cards_in_graveyard(g, p) as i32)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

/// "Each opponent loses `N` life and you gain `N` life" (CR 119.3): every opponent still in the game loses it together, and the
/// ability's controller gains `N`. Gollum, Riddle Master, Unholy Annex and Sneering Shadewriter print it of 2, and
/// `each_opponent_loses_1_life_you_gain_1` is of 1.
pub fn each_opponent_loses_life_you_gain_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, N);
    g.gain_life(item.controller, N);
    Ok(())
}

/// "Each opponent loses `amount` life. You gain life equal to the life lost this way" (CR 119.3, 608.2c): every opponent loses it
/// together and `controller` gains what was actually lost in total, measured rather than assumed since an effect can change what
/// is lost; nothing is gained when nothing was lost. Kokusho, the Evening Star (5) and Exsanguinate (X) print it.
pub fn each_opponent_loses_life_you_gain_life_lost(g: &mut dyn Game, controller: PlayerId, amount: i32) {
    let lost = g.each_opponent_loses_life(controller, amount);
    if lost > 0 {
        g.gain_life(controller, lost);
    }
}

/// "Each opponent loses 1 life and you gain 1 life" (CR 119.3): `each_opponent_loses_life_you_gain_life` of 1. Bontus's
/// Monument, Doom Reigns Supreme, Grave Venerations, Raven of Fell Omens, Thunder of Unity, Tithing Blade, Witherbloom
/// Apprentice and Dream Beavers print it.
pub fn each_opponent_loses_1_life_you_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_loses_life_you_gain_life::<1>(g, item)
}

/// "Each opponent loses X life and you gain X life, where X is the number of [subtype]s you control" (CR 119.3, 608.2h): X is
/// counted once, as the ability resolves, in the layers (the source itself among them if it is still there, and permanents the
/// opponents control not at all), the subtype read through the source's text (CR 612). Northern Air Temple's Shrines and
/// Eriette of the Charmed Apple's Auras are such counts.
pub fn each_opponent_loses_life_you_gain_life_for_each_subtype_you_control<const SUBTYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let subtype = crate::lands::word(g, item.object, SUBTYPE);
    let x = crate::permanents_with_subtype_you_control(g, item.controller, subtype) as i32;
    g.each_opponent_loses_life(item.controller, x);
    g.gain_life(item.controller, x);
    Ok(())
}

/// "Each opponent loses 1 life" (CR 119.3): every opponent still in the game loses it together. Lunar Convocation, Starscape
/// Cleric and The Meathook Massacre print it.
pub fn each_opponent_loses_1_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 1);
    Ok(())
}

/// "Each opponent loses 2 life" (CR 119.3): every opponent still in the game loses it together. Engine Rat, Leech Collector's
/// Bloodletting and The Coming of Galactus's chapters II and III print it.
pub fn each_opponent_loses_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.each_opponent_loses_life(item.controller, 2);
    Ok(())
}

/// "Reveal the top card of your library and put that card into your hand. Each opponent loses life equal to that card's mana value."
/// (CR 701.20, 119.3): the value is the card's as it was revealed (CR 608.2h), 0 for a land and for X in a library (CR 107.3g);
/// nothing happens from an empty library. Yuriko, the Tiger's Shadow and Sorin, Grim Nemesis print it.
pub fn reveal_top_to_hand_and_each_opponent_loses_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(value) = crate::library::reveal_top_to_hand(g, item.controller) {
        g.each_opponent_loses_life(item.controller, value as i32);
    }
    Ok(())
}

/// "Target player loses `n` life and you gain `n` life" (CR 119.3), and "target opponent ...": the first target, a player,
/// whichever its slot allows. A target no longer legal loses nothing (CR 608.2b), while the gain, which does not use it, is
/// still made when the resolution goes on without it (a mode of a modal spell whose other target is legal); an ability with that
/// target alone never resolves. Haunt the Network prints it with
/// the number of artifacts you control; `target_player_loses_n_life_you_gain_n` is of a printed number.
pub fn target_player_loses_life_you_gain_life(g: &mut dyn Game, item: &StackItem, n: i32) -> Result<(), Suspend> {
    if g.target_legal(item, 0)
        && let Target::Player(player) = item.target(0)
    {
        g.lose_life(player, n);
    }
    g.gain_life(item.controller, n);
    Ok(())
}

/// "Target player loses `N` life and you gain `N` life" (CR 119.3), and "target opponent ...", with `N` printed on the card:
/// `target_player_loses_life_you_gain_life` of `N`. The gain is `N`, whatever life was lost. Blood Artist prints it with 1 of a
/// player and Blood Hustler of an opponent; Vein Ripper prints 2 and Vampire Sovereign 3.
pub fn target_player_loses_n_life_you_gain_n<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_player_loses_life_you_gain_life(g, item, N)
}

/// "Defending player loses `N` life and you gain `N` life" (CR 508.5, 119.3): the player the source attacked, or the controller of
/// the planeswalker or protector of the battle it attacked, from the attack it made (`Query::defending_player`), also once it has
/// left combat. The gain does not depend on the loss. Agate-Blade Assassin prints it of 1 and Restless Fortress of 2.
pub fn defending_player_loses_life_you_gain_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(defending) = g.defending_player(item.object) {
        g.lose_life(defending, N);
    }
    g.gain_life(item.controller, N);
    Ok(())
}

/// "[This source] deals `n` damage to each opponent" (CR 120.3, 102.2): one damage event for each opponent still in the game,
/// dealt together (CR 120.2), by the resolving object as it last was if it has left (CR 113.7a). Chandra, Torch of Defiance,
/// Eye of Jace, Fiery Confluence, Impact Tremors, Warleader's Call, Vivi Ornitier, Gau, Keral Keep Disciples, Voldaren
/// Epicure and Quintorius Kand print it.
pub fn damage_each_opponent(g: &mut dyn Game, item: &StackItem, n: u32) {
    let hits: Vec<(ObjectId, Target, u32)> = g.state().opponents(item.controller).map(|p| (item.object, Target::Player(p), n)).collect();
    g.damage_together(&hits);
}

/// "[This source] deals `n` damage to each player" (CR 120.3): one damage event for each player still in the game, dealt
/// together (CR 120.2), by the resolving object as it last was if it has left (CR 113.7a). Flame Rift prints it.
pub fn damage_each_player(g: &mut dyn Game, item: &StackItem, n: u32) {
    let hits: Vec<(ObjectId, Target, u32)> = g.state().apnap().map(|p| (item.object, Target::Player(p), n)).collect();
    g.damage_together(&hits);
}

/// "[This source] deals `N` damage to each player" as the whole effect of a spell or ability (CR 120.3): `damage_each_player` with
/// the amount printed. Flame Rift prints it.
pub fn damage_each_player_n<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_player(g, item, N);
    Ok(())
}

/// "[The triggering creature] deals damage equal to its power to each opponent" (CR 120.3, 102.2, 603.6a): the creature the trigger is
/// about (`StackItem::subject`) is the source, at the power it last had on the battlefield if it has left (CR 608.2h, 113.7a); one with
/// no power (it is no longer a creature) or a negative one deals none. The damage is dealt to every opponent together (CR 120.2).
/// Champion of the Path and Pyrotechnic Performer print it.
pub fn subject_deals_damage_equal_to_its_power_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = item.subject.object() else { return Ok(()) };
    let power = crate::targets::power_or_last_known(g, creature).max(0) as u32;
    let hits: Vec<(ObjectId, Target, u32)> = g.state().opponents(item.controller).map(|p| (creature, Target::Player(p), power)).collect();
    g.damage_together(&hits);
    Ok(())
}

/// "[When this creature dies,] it deals damage equal to its power to each opponent" (CR 120.3, 102.2): the ability's source is the source
/// of the damage, at the power it last had on the battlefield if it has left (CR 608.2h, 113.7a), counters included; a negative one deals
/// none. The damage is dealt to every opponent together (CR 120.2). Heartfire Hero and Flaming Tyrannosaurus print it.
pub fn this_deals_its_power_to_each_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = crate::targets::power_or_last_known(g, item.object).max(0) as u32;
    damage_each_opponent(g, item, power);
    Ok(())
}

/// "It deals X damage to any target, where X is the number of Dragons you control." (CR 120.3, 608.2h): the Dragon the trigger is
/// about (`StackItem::subject`) is the source of the damage, not the ability's source - its lifelink, deathtouch and colours count -
/// and it is so even if it has left the battlefield by now, as it last existed there (the 2017-11-17 ruling on Scourge of Valkas);
/// X counts the Dragons the ability's controller controls as it resolves (the same rulings), so a Dragon that has left is not
/// counted. Dragon is read through the words of the ability's source (CR 612). The target is slot 0. Dragon Tempest and Scourge of
/// Valkas print it; in one place so that whose damage it is, and when X is counted, are decided once.
pub fn subject_deals_damage_equal_to_dragons_you_control_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dragon) = item.subject else { return Ok(()) };
    let subtype = g.words(item.object).subtype(Subtype::Dragon);
    let dragons = crate::permanents_with_subtype_you_control(g, item.controller, subtype) as u32;
    g.damage(dragon, item.target(0), dragons);
    Ok(())
}

/// "[This source] deals `N` damage to each opponent" as the whole effect of an ability or spell (CR 120.3, 102.2):
/// `damage_each_opponent` with the amount printed. Black Waltz No. 3, Boltwave, Quark's Bar, Sabotender and Spitfire Lagac print it.
pub fn damage_each_opponent_n<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_opponent(g, item, N);
    Ok(())
}

/// "[This source] deals that much damage to target [permanent]" for a triggered ability that carries the amount of the damage that
/// triggered it (`.damage_amount()`, CR 120.3, 603.10a): the amount is read from the trigger, the target is slot 0. Questing
/// Beast and Fear of Burning Alive print it.
pub fn this_deals_that_much_damage_to_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::damage_target(g, item, 0, item.matched_damage_amount());
    Ok(())
}

/// "It deals that much damage to each other opponent" (CR 120.3, 608.2h, 101.4) for a triggered ability whose subject is the
/// opponent hit (`.damage_amount()`): the source deals the amount to every opponent of its controller except that one, all at
/// once. U.S.S. Prometheus Prototype, Amarant Coral, Hydra Omnivore and Vincent, Vengeful Atoner print it.
pub fn this_deals_that_much_damage_to_each_other_opponent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    deals_that_much_damage_to_each_other_opponent(g, item, item.object)
}

/// `this_deals_that_much_damage_to_each_other_opponent` with `source` as the object that deals it, as it last existed if it has
/// left (CR 608.2h): Super State's "it" is the creature the Aura enchants, not the Aura.
pub fn deals_that_much_damage_to_each_other_opponent(g: &mut dyn Game, item: &StackItem, source: ObjectId) -> Result<(), Suspend> {
    damage_each_other_opponent(g, item, source, item.matched_damage_amount())
}

/// "[It] deals `amount` damage to each other opponent" (CR 120.3, 101.4): `source` deals it to every opponent of the ability's
/// controller but the one the trigger is about, all at once, as the source last existed if it has left (CR 608.2h). Parapet
/// Thrasher prints it with 4, and `deals_that_much_damage_to_each_other_opponent`'s cards with the damage dealt.
pub fn damage_each_other_opponent(g: &mut dyn Game, item: &StackItem, source: ObjectId, amount: u32) -> Result<(), Suspend> {
    let Target::Player(hit) = item.subject else { return Ok(()) };
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .opponents(item.controller)
        .filter(|&opponent| opponent != hit)
        .map(|opponent| (source, Target::Player(opponent), amount))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

/// "[This source] deals `n` damage to each opponent and you gain `n` life" (CR 120.3, 119.3): `damage_each_opponent`, then the
/// controller gains the life whether or not the damage was dealt (CR 608.2c). Extended Absence, Screeching Soulbreaker, Eye of
/// Jace, Aurelia, the Law Above, Quintorius Kand, Sanctum Lurker, Ark of Hunger and Colossus of the Blood Age print it.
pub fn damage_each_opponent_and_gain_life(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    damage_each_opponent(g, item, n);
    g.gain_life(item.controller, n as i32);
    Ok(())
}

/// "This source deals N damage to that permanent's controller", the permanent being the trigger's subject: its controller
/// as the ability resolves, or as it last existed if it has left the battlefield (CR 608.2h), with no target and no
/// retest of the trigger condition. The damage is dealt by the ability's source, as it last existed if it has left
/// (CR 113.7a); none is dealt to a player who has left the game (CR 102.1, 120.1, 800.4a), which the core's damage sees to. Rampaging
/// Ferocidon and Tetsuko Umezawa, Pursuer (1), Ankh of Mishra, Bonecrusher Giant (of a spell), Dingus Egg and Psychic Venom (2) print it.
pub fn ping_subject_controller<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(subject) = item.subject.object() {
        let controller = g.controller(subject);
        g.damage(item.object, Target::Player(controller), N);
    }
    Ok(())
}

/// "This creature deals N damage to that creature" (CR 120.3, 509.3b, 608.2h): the creature the trigger is about (`StackItem::subject`)
/// is dealt N damage by the ability's source. If it has left the battlefield as the ability resolves it is a new object, and the
/// damage deals nothing to it (CR 400.7). Inferno Elemental (3), Kolaghan Aspirant, Somberwald Vigilante, Ashmouth Hound, Ornery Goblin and
/// Skewer Slinger (1), and Kessig Forgemaster (1, and 2 on its back) print it.
pub fn damage_that_creature<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, item.subject, N);
    Ok(())
}

/// Compatibility name for `ping_subject_controller`: the trigger's permanent subject identifies the controller.
pub fn damage_subject_controller<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    ping_subject_controller::<N>(g, item)
}

/// "Its controller loses N life", "that creature's controller", "that spell's controller" (CR 119.3): the controller of the
/// permanent or spell a trigger fired about (its subject), as the ability resolves, or its last one if it has gone (CR
/// 608.2h). Contaminated Ground, Corrupted Roots and Pooling Venom (2), Blood Reckoning, Hissing Miasma and Revenge of Ravens
/// (1, of the attacking creature) and Forsaken Wastes (5, of a spell) print it.
pub fn lose_life_subject_controller<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(subject) = item.subject.object() {
        g.lose_life(g.controller(subject), N);
    }
    Ok(())
}

/// "When enchanted land becomes tapped, destroy it" (CR 608.2, 701.8a): destroys the land the trigger is about, if it is
/// still on the battlefield. Blight, Spreading Algae and Uncontrolled Infestation print it.
pub fn destroy_the_land_that_became_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let objects = item.subject.object().into_iter().collect::<Vec<ObjectId>>();
    g.destroy_all(&objects);
    Ok(())
}

/// "This source deals 1 damage to you" (CR 120.3, 608.2h): use the ability's controller.
/// City of Brass, Serendib Efreet, Mana Vault, Callous Inspector and Chandra's emblem print it.
pub fn source_deals_one_to_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    source_deals_to_controller::<1>(g, item)
}

/// "This source deals that much damage to that source's controller", the source being the trigger's subject and the amount what the
/// trigger matched (`.damage_amount()`): `ping_subject_controller` for the amount the event had, the controller read as the ability
/// resolves or as the subject last existed (CR 608.2h). Justice and Tephraderm (of a spell) print it.
pub fn that_much_damage_to_subject_controller(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(subject) = item.subject.object() {
        let controller = g.controller(subject);
        g.damage(item.object, Target::Player(controller), item.matched_damage_amount());
    }
    Ok(())
}

/// "This source deals `N` damage to you" (CR 120.3, 113.7a) as a whole effect: to the ability's controller, from the source as it is
/// or last existed on the battlefield. Sell-Sword Brute and Smoldering Efreet (2, as they die) print it.
pub fn source_deals_to_controller<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, Target::Player(item.controller), N);
    Ok(())
}

const HAVE_IT_DEAL_DAMAGE: Question = Question::new("DealDamage", "have {source} deal the damage to the target?", "", "Deal damage", "Don't").no_default();

/// "You may have it deal [`amount`] damage to [target]" (CR 603.5, 608.2d, 120.3): the target, slot 0, was chosen as the ability was
/// put on the stack; its controller chooses whether the damage is dealt as it resolves. The source deals it as it is or last
/// existed (CR 113.7a). Mordant Dragon (that much) and Ruination Rioter (a count of cards) print it with an amount read as the
/// ability resolves.
pub fn may_have_this_deal_damage_to_target(g: &mut dyn Game, item: &StackItem, amount: u32) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&HAVE_IT_DEAL_DAMAGE))? {
        crate::damage_target(g, item, 0, amount);
    }
    Ok(())
}

/// `may_have_this_deal_damage_to_target` with a printed amount, as a whole effect: "you may have it deal 1 damage to any target".
/// Goblin Arsonist and Spark Mage print it.
pub fn may_have_this_deal_n_damage_to_target<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_have_this_deal_damage_to_target(g, item, N)
}

/// At the beginning of enchanted permanent's controller's upkeep, this Aura deals N damage to that player.
/// Cursed Land, Feedback, Wanderlust and Warp Artifact print it (CR 503.1a, 608.2h).
/// Pair the matcher and effect so its host subject and saved upkeep player have one shared contract.
pub const fn enchanted_permanents_upkeep_damage<const N: u32>(text: &'static str) -> AbilityDef {
    triggered(crate::triggers::ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP_HOST, damage_upkeep_player::<N>, text)
}

fn damage_upkeep_player<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.damage(item.object, Target::Player(PlayerId(item.data[0] as u8)), N);
    Ok(())
}

const PAY_TO_PREVENT_AURA_DAMAGE: Question = Question::new(
    "PayToPreventAuraDamage",
    "pay any amount of mana?",
    "This Aura then deals 2 damage to you, and 1 of that damage is prevented for each mana you paid",
    "Pay {cost}",
    "Don't pay",
);

/// "At the beginning of the upkeep of enchanted [permanent]'s controller, that player may pay any amount of mana. This Aura
/// deals 2 damage to that player. Prevent X of that damage, where X is the amount of mana that player paid this way." (CR
/// 503.1a, 608.2d, 608.2c, 615.7.) Errant Minion (enchant creature) and Power Leak (enchant enchantment) print it; the card
/// lists `UPKEEP_DAMAGE_PREVENTED_BY_MANA_PAID` first in its `granted_preventions`. "That player" is the enchanted permanent's
/// controller whose upkeep it is, fixed as the ability triggers (CR 603.3), whoever controls the permanent or the Aura by now.
/// Any amount of mana is one mana, of any type, paid any number of times, the number chosen by the payer as they pay - a cost
/// with no {X} in it, so mana that may be spent only on costs that contain {X} can't pay it; declining pays none (a player
/// who has left the game pays nothing, CR 800.4f, and is dealt no damage, CR 800.4a). The damage is dealt by the Aura - as it
/// last existed, if it has left the battlefield (CR 113.7a) - and the prevention is a shield of X on that damage alone,
/// ordered by that player with any other effect on it (CR 616.1), preventing none of damage that can't be prevented (CR
/// 615.12) and none of any later damage.
pub const fn enchanted_permanents_upkeep_damage_prevented_by_mana_paid(text: &'static str) -> AbilityDef {
    triggered(crate::triggers::ENCHANTED_PERMANENTS_CONTROLLERS_UPKEEP_HOST, pay_then_upkeep_damage_preventing_paid, text)
}

/// The prevention `enchanted_permanents_upkeep_damage_prevented_by_mana_paid` applies: damage dealt by the Aura
/// (`prevention::DAMAGE_DEALT_BY`), up to the mana paid. Listed first in the card's `granted_preventions`.
pub const UPKEEP_DAMAGE_PREVENTED_BY_MANA_PAID: GrantedPreventionDef =
    GrantedPreventionDef { hint: "prevents X of that damage, X the mana paid", ..crate::prevention::DAMAGE_DEALT_BY }
        .text("Prevent X of that damage, where X is the amount of mana that player paid this way.");

fn pay_then_upkeep_damage_preventing_paid(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = PlayerId(item.data[0] as u8);
    let paid = g.may_pay_times(g.item_asker(item, player), item.object, mana("{1}"), ANY_NUMBER_OF_TIMES, &PAY_TO_PREVENT_AURA_DAMAGE)?;
    g.damage_preventing(item.object, Target::Player(player), 2, paid, item.ability.card, 0);
    Ok(())
}

/// "Surveil N" (CR 701.25) for the ability's controller. The surveil lands and Dragon's Rage Channeler print it.
pub fn surveil(g: &mut dyn Game, item: &StackItem, n: usize) -> Result<(), Suspend> {
    crate::surveil(g, item.controller, item.object, n)
}

/// "Surveil 2, then draw a card" (CR 701.25, 121.1, 608.2c): the surveil is complete, its own triggers waiting, before the
/// draw. Test of Priorities' first mode, Discovery // Dispersal and Found Footage's sacrifice
/// ability print it.
pub fn surveil_2_then_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    surveil(g, item, 2)?;
    draw(g, item, 1)
}

/// "Surveil 2, then draw two cards. You lose 2 life." (CR 701.25, 121.1, 119.3, 608.2c): the surveil is complete, its own triggers
/// waiting, before the draw; the life is lost as the second sentence. Cruel Truths, Risky Research and Diresight print it.
pub fn surveil_2_then_draw_2_you_lose_2_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    surveil(g, item, 2)?;
    draw(g, item, 2)?;
    g.end_sentence();
    g.lose_life(item.controller, 2);
    Ok(())
}

/// "Reveal the top card of your library. Draw a card if it's an artifact card." (CR 701.20a, 121.1): the card revealed
/// stays on top unless it is an artifact, in which case it is the card drawn. `may` makes the revealing its controller's
/// choice ("you may reveal it"); an empty library reveals nothing and a nonartifact card is left on top, so neither
/// draws. Says whether a card was drawn, for text that does something else when it wasn't ("If you don't draw a card this
/// way"). Iron Lad, Diverging Destiny reveals it, B'Elanna Torres, Scrapper may.
pub fn reveal_top_and_draw_if_artifact(g: &mut dyn Game, item: &StackItem, may: Option<&'static Question>) -> Result<bool, Suspend> {
    let player = item.controller;
    let Some(&top) = crate::top_of_library(g, player, 1).first() else { return Ok(false) };
    if let Some(question) = may {
        if !ask_may(g, player, item.object, Purpose::Ask(question))? {
            return Ok(false);
        }
    }
    g.reveal(player, &[top]);
    if !g.chars(top).is(CardType::Artifact) {
        return Ok(false);
    }
    // A replacement effect (dredge, CR 702.52a) can take the draw's place; "didn't draw" is asked of the history (CR 614.6).
    let drawn_before = g.history().drawn(player);
    g.draw(player, 1);
    Ok(g.history().drawn(player) != drawn_before)
}

/// "Choose a card name" / "choose a land card name" (CR 201.4, 201.4a) as an ability resolves: the controller names a card of
/// `kind` (an unscripted player the `suggestion`), and the name is remembered by the ability's source as the object it is (CR
/// 607.2d), for the rest of its text to refer to (`GameState::chosen_card`). The name chosen, if one was; if the source has left
/// the battlefield by then the choice is made and nothing keeps it. Medomai's Prophecy and Petrified Hamlet print it.
pub fn choose_a_card_name(g: &mut dyn Game, item: &StackItem, kind: NameKind, suggestion: Option<CardId>) -> Result<Option<CardId>, Suspend> {
    let Some(name) = name_a_card(g, item, kind, suggestion)? else { return Ok(None) };
    g.remember_chosen_name(g.linked(item), name);
    Ok(Some(name))
}

/// "Choose a card name" (CR 201.4) as a spell or ability resolves, the name remembered by nothing: the controller names a
/// card of `kind` (an unscripted player the `suggestion`). For a choice the resolution hands on itself - to the delayed
/// ability it creates (`Game::delayed_trigger_carrying`: The Clone Saga's chapter III) - rather than one its source keeps
/// (`choose_a_card_name`). The name chosen, if one was.
pub fn name_a_card(g: &mut dyn Game, item: &StackItem, kind: NameKind, suggestion: Option<CardId>) -> Result<Option<CardId>, Suspend> {
    let ask = RequestKind::ChooseName { source: item.object, looked_at: Vec::new(), suggestion, kind };
    let Answer::Name(Some(name)) = g.ask(item.controller, ask)? else { return Ok(None) };
    Ok(Some(name))
}

/// "Choose a nonland card name. Target player reveals their hand and discards all cards with that name" (CR 201.4, 701.20a, 701.9a):
/// the name is chosen as this resolves, before the hand is seen, and is asked for even when the hand is empty. Cabal Therapist
/// and Cabal Therapy print it.
pub fn name_a_nonland_card_first_target_discards_all_with_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let Some(name) = name_a_card(g, item, NameKind::NONLAND, None)? else { return Ok(()) };
    let hand = g.state().zone(Zone::hand(player)).to_vec();
    g.reveal(player, &hand);
    let named: Vec<ObjectId> = hand.into_iter().filter(|&id| crate::library::object_has_name(g, id, name)).collect();
    g.discard_revealed(&named);
    Ok(())
}

/// "Search your library for a basic Plains card, reveal it, put it into your hand, then shuffle." (CR 701.23): only a card
/// with the basic supertype counts (CR 205.4c), Plains is read through the source's words (CR 612), and a search for a quality
/// may find nothing (CR 701.23b). Gloryheath Lynx, Oberth-Class Starship and The Birth of Meletis print it as a whole effect.
pub fn search_for_a_basic_plains_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::library::find_to_hand(g, item.controller, item.object, crate::select::BASIC_PLAINS_CARD, true)?;
    Ok(())
}

/// "As this permanent enters, choose a card name." (CR 614.12a, 201.3): any card's name, a land's too, recorded as the entering
/// object's chosen name, for its other text to refer to (`GameState::chosen_card`). Gideon's Intervention and Runed Halo print it.
pub fn as_this_enters_choose_a_card_name(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    enters_with_a_chosen_name(g, entering, NameKind::ANY)
}

/// "As this permanent enters, choose a nonland card name." (CR 614.12a, 201.3): recorded as the entering object's chosen name,
/// for its other text to refer to (`GameState::chosen_card`). Kai Winn, Faithless Leader and Skyseer's Chariot print it.
pub fn as_this_enters_choose_a_nonland_card_name(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    enters_with_a_chosen_name(g, entering, NameKind::NONLAND)
}

/// "As this permanent enters, choose [a card name of `kind`]" (CR 614.12a, 201.4), for an ability that chooses something else besides:
/// Booby Trap's opponent. The two above are the whole of it.
pub fn enters_with_a_chosen_name(g: &mut dyn Game, entering: &mut Entering, kind: NameKind) -> Result<(), Suspend> {
    let ask = RequestKind::ChooseName { source: entering.object, looked_at: Vec::new(), suggestion: None, kind };
    if let Answer::Name(name) = g.ask(entering.controller, ask)? {
        entering.chosen_card = name;
    }
    Ok(())
}

/// "Return target <permanent> to its owner's hand. Surveil N." as one spell's whole effect, for its first target.
/// Banishing Betrayal (nonland permanent, surveil 1) and Ephara's Dispersal (creature, surveil 2) print it. A spell whose
/// only target has become illegal does nothing at all (CR 608.2b), so there is no surveil then; otherwise the surveil
/// follows whether or not the permanent actually moved.
pub fn return_first_target_to_hand_then_surveil<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[permanent]);
    g.end_sentence();
    surveil(g, item, N)
}

/// "Return target [permanent] to its owner's hand. Scry N" (CR 701.22, 608.2c), for its first target: the scry follows whether or not the
/// permanent really moved; with its only target illegal the spell does neither (CR 608.2b). Voyage's End, Select for Inspection
/// and Nobody (one each) print it.
pub fn return_first_target_to_hand_then_scry<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    return_first_target_to_hand(g, item)?;
    scry(g, item, N)
}

/// "Return target [permanent] to its owner's hand. If this spell was kicked, draw a card" (CR 702.33e, 608.2c). A spell whose
/// only target has become illegal does nothing at all (CR 608.2b), so there is no draw then; otherwise the draw follows
/// whether or not the permanent really moved. Into the Roil and Whoosh print it.
pub fn return_first_target_to_hand_then_draw_if_kicked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    return_first_target_to_hand(g, item)?;
    g.end_sentence();
    if item.kicked > 0 {
        draw(g, item, 1)?;
    }
    Ok(())
}

/// "You win the game." (CR 104.2b) as an ability's whole effect. Hellkite Tyrant, Peace in Our Time, Simic Ascendancy, Zenos yae
/// Galvus and Barren Glory print it, each with its own condition.
pub fn you_win_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.win_game(item.controller);
    Ok(())
}

/// "You lose the game" (CR 104.3e) as an ability's whole effect. Demonic Pact, Kobayashi Maru Scenario, Glorious End, Lich, Lich's
/// Mastery and Phage the Untouchable print it.
pub fn you_lose_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_game(item.controller);
    Ok(())
}

/// "That player loses the game" (CR 104.3e): the player the trigger is about. Vraska, Golgari Queen's emblem, Summon: Primal Odin and
/// Phage the Untouchable print it.
pub fn that_player_loses_the_game(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.lose_game(player);
    }
    Ok(())
}

/// "Take an extra turn after this one" (CR 500.7) as an ability's whole effect: the controller's, taken before any extra turn created
/// earlier. Time Walk, Time Sieve, Emrakul, the Aeons Torn and Medomai the Ageless print it.
pub fn take_an_extra_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_extra_turns(item.controller, 1);
    Ok(())
}

/// "Take an extra turn after this one. Exile [this spell]" (CR 500.7, 608.2n): the exile is the spell's own last instruction, so its card is
/// put into exile as it resolves and not into its owner's graveyard. Temporal Mastery, Temporal Trespass and Twice Upon a Time print it,
/// and Part the Waterveil before its awaken.
pub fn take_an_extra_turn_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    take_an_extra_turn(g, item)?;
    exile_this(g, item)
}

/// "Target player skips their next combat phase" (CR 500.11, 614.10) as an ability's whole effect, the player being its first target: the
/// next one that would begin for them, this turn's if it is still to come; two such effects skip two (CR 614.10a). "Target opponent" is
/// the slot's to say. Stonehorn Dignitary and Revenant Patriarch print it.
pub fn target_player_skips_their_next_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.skip_next(item, player, SkippedPart::CombatPhase);
    }
    Ok(())
}

/// "Target player takes N extra turns after this one" (CR 500.7) as a spell's whole effect or its first instruction, the player being its
/// first target; one that has become illegal takes none (CR 608.2b). Time Warp, Walk the Aeons (one) and Time Stretch (two) print it.
pub fn target_player_takes_extra_turns<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.add_extra_turns(player, N);
    }
    Ok(())
}

/// "That player skips their next [step or phase]" (CR 500.11, 614.10) for the player the trigger is about: each such effect is a skip of
/// its own, so a second before the first is used up skips the one after it as well (CR 614.10a). Blinding Angel (combat phase) and Shisato,
/// Whispering Hunter (untap step) print it.
pub fn that_player_skips_their_next(g: &mut dyn Game, item: &StackItem, part: SkippedPart) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.skip_next(item, player, part);
    }
    Ok(())
}

/// "This creature gets +3/+3 until end of turn. You skip your next turn" (CR 608.2c, 614.10): two sentences, followed in order; the turn
/// is skipped even if the creature has left the battlefield by then. Chronatog and Chronatog Totem print it.
pub fn this_gets_three_and_you_skip_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets::<3, 3>(g, item)?;
    g.end_sentence();
    you_skip_your_next_turns::<1>(g, item)
}

/// "There is an additional beginning phase after this phase" (CR 500.8): a whole beginning phase (untap, upkeep and draw steps, CR
/// 501-504) put directly after the phase under way. It is the current turn's, so effects "until your next turn" do not expire at it (the
/// 2020-11-10 ruling). Sphinx of the Second Sun and Shadow of the Second Sun print it.
pub fn an_additional_beginning_phase(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Beginning)]);
    Ok(())
}

/// "[That player gets] an additional upkeep step after this step" (CR 500.9): in the turn under way, after the step the ability resolves
/// in. The Ninth Doctor and Paradox Haze print it.
pub fn an_additional_upkeep_step(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    g.add_upkeep_step();
    Ok(())
}

/// "You skip your next N turns" (CR 614.10, 614.10a) as an ability's whole effect: each skip waits for a turn of the controller's that
/// would begin, so two of them skip two turns. Eater of Days (two) and Wormfang Manta (one) print it.
pub fn you_skip_your_next_turns<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.skip_next_turns(item.object, item.controller, N);
    Ok(())
}

/// "You get {E}..." (CR 107.14, 122.1), `N` energy counters, as an ability's whole effect. Primal Prayers and Gonti's Aether Heart
/// (two) print it, and other cards that enter with energy.
pub fn you_get_energy<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.change_energy(item.controller, N);
    Ok(())
}

/// "Scry N" (CR 701.22) for the ability's controller. The scry lands (Crystal Grotto, Temple of Deceit) print it.
pub fn scry(g: &mut dyn Game, item: &StackItem, n: usize) -> Result<(), Suspend> {
    crate::scry(g, item.controller, item.object, n)
}

/// "Scry N, then reveal the top card of your library" (CR 701.22, 701.20a) for the ability's controller: the scry is done in full
/// (CR 608.2c), then the card on top is revealed and returned for the ability to act on. An empty library reveals nothing, so
/// the result is `None`. Putrid Cyclops (scry one), Llanowar Empath (scry two) and Sifter Wurm
/// (scry three) print it.
pub fn scry_then_reveal_top<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<Option<ObjectId>, Suspend> {
    scry(g, item, N)?;
    g.end_sentence();
    let Some(&top) = crate::top_of_library(g, item.controller, 1).first() else { return Ok(None) };
    g.reveal(item.controller, &[top]);
    Ok(Some(top))
}

/// "Scry N, then reveal the top card of your library. [This] deals damage equal to that card's mana value to that [target]" (CR 701.22,
/// 701.20a, 202.3, 608.2c): the card the scry left on top is revealed and stays there, and its mana value as it is in the library is the
/// damage dealt to the first target. An empty library reveals nothing, so no damage is dealt. Riddle of Lightning and Judge Unworthy
/// (three each) print it.
pub fn scry_then_damage_first_target_by_top_mana_value<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(top) = scry_then_reveal_top::<N>(g, item)? else { return Ok(()) };
    let mana_value = g.mana_value(top);
    g.end_sentence();
    crate::damage_target(g, item, 0, mana_value);
    Ok(())
}

/// "Scry N, then draw a card" (CR 701.22, 121.1): the scry is done in full, then the card is drawn. Opt, Preordain, Omen of the Sea,
/// The Legend of Kuruk's chapters and the Shard token print it.
pub fn scry_then_draw<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    scry(g, item, N)?;
    g.end_sentence();
    draw(g, item, 1)
}

/// "Tap target creature. Scry N. Draw a card." (CR 701.26a, 701.22, 121.1): the targets still legal are tapped, then `scry_then_draw`.
/// A spell with "up to one target" and none chosen still scries and draws. Plunge into Winter and Hithlain Knots print it.
pub fn tap_targets_then_scry_and_draw<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tap_targets(g, item)?;
    scry_then_draw::<N>(g, item)
}

/// "Scry N, then draw two cards" (CR 701.22, 121.1): `scry_then_draw` with two cards drawn. Foresee (four), Arwen's Gift and Behold the
/// Multiverse (two) print it.
pub fn scry_then_draw_two<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    scry(g, item, N)?;
    draw(g, item, 2)
}

/// "Look at the top three cards of your library, then put them back in any order. You may shuffle. Draw a card." (CR 701.24,
/// 121.1): the cards looked at are put back by the player in any order (`DistributeCards` with the whole library top as the
/// destination), and the player may shuffle instead; the draw comes last. Ponder and Pondering Mage print it.
pub fn look_at_top_three_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let looked = crate::top_of_library(g, player, 3);
    if !looked.is_empty() {
        let ask = RequestKind::DistributeCards {
            source: item.object,
            cards: looked.clone(),
            destinations: vec![Destination { kind: DestinationKind::LibraryTop, min: 0, max: u32::MAX, eligible: looked }],
            may_shuffle: true,
        };
        if let Answer::Placements { placements, shuffle } = g.ask(player, ask)? {
            if shuffle {
                g.shuffle(player);
            } else {
                g.arrange_library(player, &placements[0], &[]);
            }
        }
    }
    draw(g, item, 1)
}

/// "Each player shuffles the cards from their hand into their library, then draws that many cards" (CR 608.2, 121.1): every hand
/// goes into its owner's library at once; a player with no card in hand still shuffles (CR 701.24d), and each player draws as
/// many cards as they shuffled into their own library (the 2007-09-16 ruling), in turn order, counting each that the shuffle
/// moved wherever it ended up (`moved_this_way`): a commander put into the command zone instead (CR 903.9b) too. Winds of
/// Change and Whirlpool Warrior's sacrifice ability print it.
pub fn each_player_shuffles_hand_into_library_then_draws(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    shuffle_hands_into_libraries_then_draw(g, &players);
    Ok(())
}

/// "Shuffle the cards from your hand into your library, then draw that many cards" (CR 608.2, 121.1): the same as
/// `each_player_shuffles_hand_into_library_then_draws` for the ability's controller alone (Whirlpool Rider, Whirlpool Drake
/// and Whirlpool Warrior's enters-the-battlefield ability print it), so an empty hand still shuffles and draws nothing.
pub fn shuffle_your_hand_into_library_then_draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    shuffle_hands_into_libraries_then_draw(g, &[item.controller]);
    Ok(())
}

fn shuffle_hands_into_libraries_then_draw(g: &mut dyn Game, players: &[PlayerId]) {
    let hands: Vec<ObjectId> = players
        .iter()
        .flat_map(|&p| g.state().zone(Zone::hand(p)).iter().copied())
        .filter(|&id| !g.state().obj(id).token && !g.state().obj(id).card_copy)
        .collect();
    let shuffled_in = moved_this_way(g, &hands, |g| {
        g.put_into_library(&hands, LibraryPlace::ShuffledIn);
    });
    for &player in players {
        if !hands.iter().any(|&id| g.state().obj(id).owner == player) {
            g.shuffle(player);
        }
    }
    g.end_sentence();
    for &player in players {
        let shuffled = shuffled_in.iter().filter(|&&id| g.state().obj(id).owner == player).count() as u32;
        if g.state().in_game(player) {
            g.draw(player, shuffled);
        }
    }
}

/// "Scry 2" (CR 701.22) for the ability's controller, as a function the ability takes whole. Candy Trail, Giant's Boulder,
/// Oteclan Landmark, Planetarium of Wan Shi Tong, Simulacrum Synthesizer, Stormwing Entity and Guardian of New Benalia print it.
pub fn scry_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    scry(g, item, 2)
}

/// "Scry 1" (CR 701.22) for the ability's controller, as a function the ability takes whole: `scry_two` with one. Sigiled
/// Starfish ("{T}: Scry 1"), Geist of the Archives (at your upkeep) and Reaper of the Wilds (another creature dies) print it.
pub fn scry_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    scry(g, item, 1)
}

/// "If it's your turn, scry 2" (CR 701.22, 608.2c): asked as the spell resolves, of the player who controls it, so it is no scry on
/// another player's turn. Fated Conflagration, Fated Infatuation, Fated Intervention, Fated Retribution and Fated Return end with it.
pub fn scry_two_if_its_your_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.state().turn.active == item.controller { scry_two(g, item) } else { Ok(()) }
}

/// "Flip a coin until you lose a flip" (CR 705.1, 705.2) for the ability's controller: the controller flips one coin after another
/// and stops at the first flip they lose. Each flip they win is its own event, so "whenever a player wins a coin flip" triggers
/// once for each (CR 603.2, 705.2). Zndrsplt, Eye of Wisdom and Okaun, Eye of Chaos print it.
pub fn flip_coins_until_you_lose_a_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    while g.flip_coin(item.controller) {}
    Ok(())
}

/// "Venture into the dungeon" (CR 701.49): the controller of the spell or ability moves on in the dungeon they are in, or enters
/// one of their choice. Dungeon Map, Veteran Dungeoneer and Planar Ally print it.
pub fn venture_into_the_dungeon(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.venture_into_the_dungeon(item.controller)
}

/// "You become the monarch" (CR 726.1). Aragorn, King of Gondor and Court of Garenbrig print it.
pub fn become_monarch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.become_monarch(item.controller);
    Ok(())
}

/// "You get an experience counter" (CR 122.1) for the ability's controller: a counter on the player, so it stays when the permanent
/// that gave it leaves. Meren of Clan Nel Toth and Katara, Waterbending Master print it.
pub fn get_an_experience_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_experience(item.controller, 1);
    Ok(())
}

/// "You take the initiative" (CR 727.2). Passageway Seer and Seasoned Dungeoneer print it.
pub fn take_the_initiative(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.take_initiative(item.controller);
    Ok(())
}

/// "If you have the initiative" (CR 727.1) as the condition of a triggered ability (CR 603.4): whether the ability's controller has
/// it, asked as the ability would trigger and again as it resolves. Passageway Seer, Feywild Caretaker, Imoen, Mystic Trickster,
/// Safana, Calimport Cutthroat and Rasaad yn Bashir print it.
pub fn you_have_the_initiative(q: &dyn Query, asker: &Asker) -> bool {
    q.state().player(asker.controller).initiative
}

/// "Put a loyalty counter on [this planeswalker]" (CR 122.1, 306.5b): the ability's source, if it is still the permanent that
/// triggered. Ajani Resolute, Tezzeret, Cruel Captain and Ral, Crackling Wit print it.
pub fn put_loyalty_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::Loyalty, 1);
    Ok(())
}

/// "Put a loyalty counter on [this planeswalker] for each creature [`player`] controls" (CR 122.1, 306.5b, 608.2h): the creatures are
/// counted as the ability resolves and the counters go on together, none if there are none. A planeswalker that has left gets
/// nothing. Huatli, Radiant Champion (you) and Gideon, Champion of Justice (target opponent) print it.
pub fn loyalty_counter_on_this_for_each_creature_controlled_by(g: &mut dyn Game, item: &StackItem, player: PlayerId) {
    let creatures = crate::creatures_you_control(g, player) as i32;
    if creatures > 0 && crate::targets::permanent(g, item.object) {
        g.add_counters(item.object, CounterKind::Loyalty, creatures);
    }
}

/// "Add one mana of any color" (CR 106.1b, 605.1b): the color is chosen by the ability's controller as it resolves; an ability
/// that adds mana and is not a mana ability goes on the stack. Lotus Cobra, The Legend of Roku and Outcaster Trailblazer print it.
pub fn add_one_mana_of_any_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = crate::choose_color(g, item.controller, item.object)?;
    g.add_mana(item.controller, color.mana(), 1);
    Ok(())
}

/// "Target player discards N cards at random" (CR 701.9b, 608.2b): the first target. Gwendlyn Di Corci and Mindwhip Sliver print it
/// of one, Hymn to Tourach of two.
pub fn target_player_discards_at_random<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    crate::discard_at_random(g, player, N);
    Ok(())
}

/// "Each opponent discards a card" (CR 701.9, 101.4): each opponent still in the game chooses in turn order from the active player (APNAP) and the cards are
/// discarded together; one with no card in hand does not discard. Rank Rat, Aclazotz, Deepest Betrayal and Hopeless Nightmare
/// print it.
pub fn each_opponent_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    crate::each_discards_a_card(g, &opponents, item.object)?;
    Ok(())
}

/// "Each opponent discards N cards" (CR 701.9, 101.4): `each_opponent_discards_a_card` for more than one; an opponent with fewer in hand
/// discards them all. Tasigur's Cruelty, Let's Play a Game, Bite of the Black Rose and Junji, the Midnight Sky print it of two.
pub fn each_opponent_discards_cards<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    crate::each_discards_cards(g, &opponents, item.object, N)?;
    Ok(())
}

/// "Destroy target [permanent]. Its controller discards a card" (CR 701.8a, 701.9a, 608.2c): the permanent's controller as the spell
/// resolves, read before it is destroyed, chooses and discards a card, whether or not it was destroyed (an indestructible one
/// stays, and its controller discards all the same). Nothing happens if the target is no longer a legal one (CR 608.2b).
/// Assassin's Strike (a creature) and Desecrated Earth (a land) print it.
pub fn destroy_first_target_then_its_controller_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(permanent);
    crate::destroy_target(g, item, 0);
    crate::discard_chosen(g, its_controller, item.object, 1)?;
    Ok(())
}

/// "Each player discards a card" (CR 701.9, 101.4): every player still in the game chooses in turn order from the active player
/// and the cards are discarded together; one with no card in hand does not discard. Rotting Rats, Liliana of the Veil and
/// Geier Reach Sanitarium print it.
pub fn each_player_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    crate::each_discards_a_card(g, &players, item.object)?;
    Ok(())
}

/// "Each player draws a card, then discards a card" (CR 121.2c, 101.4, 701.9): everyone draws in turn order from the active player,
/// the draws are all done, and then each chooses a card of their hand, the drawn one included, and the cards are discarded together.
/// Lore Broker and Geier Reach Sanitarium print it.
pub fn each_player_draws_then_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_player_draws_a_card(g, item)?;
    g.end_sentence();
    each_player_discards_a_card(g, item)
}

/// "Each player draws `DRAW` cards, then discards `DISCARD` cards at random" (CR 121.2c, 101.4, 701.9b): everyone draws in turn order
/// from the active player, then cards of each hand are picked at random, a smaller hand going whole, and all of them are
/// discarded together. Burning Inquiry (three and three) and Noggle Ransacker (two and one) print it.
pub fn each_player_draws_then_discards_at_random<const DRAW: u32, const DISCARD: usize>(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    each_of_draws_then_discards_at_random(g, &players, DRAW, DISCARD);
    Ok(())
}

/// "[These players] each draw a card, then discard a card at random" (CR 121.2c, 101.4, 701.9b): `players`, given in turn order from
/// the active player, draw, and once every draw is done cards of each hand are picked at random and all of them are discarded
/// together. Zurzoth, Chaos Rider prints it of you and the players its Devils attacked, Burning Inquiry and Noggle Ransacker of every
/// player (`each_player_draws_then_discards_at_random`).
pub fn each_of_draws_then_discards_at_random(g: &mut dyn Game, players: &[PlayerId], draw: u32, discard: usize) {
    for &player in players {
        g.draw(player, draw);
    }
    let mut discarded = Vec::new();
    for &player in players {
        discarded.extend(crate::cards_at_random_from_hand(g, player, discard));
    }
    g.discard_at_random(&discarded, false);
}

/// "Draw N cards, then discard one of them" (CR 121.1, 701.9a): the controller draws `N` cards, the draw is done, then chooses one of
/// the drawn cards still there (not any other card of the hand; nothing when none was drawn) and discards it.
/// Soldevi Sage draws three and Krovikan Sorcerer draws two.
pub fn draw_n_then_discard_one_of_them<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().all().len();
    g.draw(item.controller, N);
    let drawn: Vec<ObjectId> = g
        .history()
        .all()[before..]
        .iter()
        .filter_map(|record| match record.event {
            Event::Drew { player: who, card, .. } if who == item.controller
                && g.state().zone(Zone::hand(item.controller)).contains(&card) => {
                Some(card)
            }
            _ => None,
        })
        .collect();
    let cards = crate::choose::select(
        g,
        item.controller,
        item.object,
        Purpose::Discard,
        drawn,
        crate::select::Selection::new(crate::select::Count::AsManyAsCan(1)),
    )?;
    g.discard_together(&cards);
    Ok(())
}

/// "Draw a card for each +1/+1 counter on it" when it leaves the battlefield (CR 603.10a, 608.2h): the +1/+1 counters it had as it
/// last existed on the battlefield, drawn one at a time (CR 121.2). Thought Gorger and Toothy, Imaginary Friend print it.
pub fn draw_a_card_for_each_plus_one_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::PlusOne);
    g.draw(item.controller, counters as u32);
    Ok(())
}

/// "That player discards a card" (CR 701.9a-b): the player a trigger fired about (`Fired::about(Target::Player(..))`, its
/// subject) chooses the card. Sedraxis Specter, Abyssal Specter and Sword of Feast and Famine print it.
pub fn that_player_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    crate::discard_chosen(g, player, item.object, 1)?;
    Ok(())
}

/// "That player discards N cards" (CR 701.9a-b): the player the trigger is about (`Fired::about`) chooses them, their whole hand if
/// it holds fewer, and they are discarded together. Okiba-Gang Shinobi and Lightning Skelemental print it of two.
pub fn that_player_discards_cards<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        crate::discard_chosen(g, player, item.object, N)?;
    }
    Ok(())
}

/// "That player discards a card at random" (CR 701.9b): the subject player (`Fired::about`) discards one card chosen at random,
/// none if their hand is empty. Hypnotic Specter and Rakdos Ringleader print it.
pub fn that_player_discards_a_card_at_random(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    crate::discard_at_random(g, player, 1);
    Ok(())
}

/// "Defending player discards a card" (CR 508.5, 701.9): the defending player of the ability's source, the creature that
/// attacked (`Query::defending_player`), chooses and discards one card; nothing is asked of an empty hand. Slate Street
/// Ruffian and Alley Grifters (when it becomes blocked), Abyssal Nightstalker (when it attacks and isn't blocked) and
/// Shrieking Specter (when it attacks) print it.
pub fn defending_player_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    crate::discard_chosen(g, player, item.object, 1)?;
    Ok(())
}

/// "Defending player sacrifices a creature of their choice" (CR 508.5, 701.21a): the defending player of the ability's source, the
/// creature that attacked - the player it attacked, or the controller of the planeswalker or protector of the battle it attacked
/// (`Query::defending_player`), as it last was if it has left combat (CR 506.4). A player with no creature sacrifices nothing.
/// Thraximundar and Nefarox, Overlord of Grixis (when it attacks alone) print it.
pub fn defending_player_sacrifices_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = g.defending_player(item.object) else { return Ok(()) };
    crate::sacrifice_chosen(g, player, item.object, 1, |chars| chars.is(CardType::Creature))?;
    Ok(())
}

/// "Each opponent discards a card and loses N life" (CR 701.9, 119.3, 608.2c): the discard is the first sentence of the
/// instruction, the life loss follows whether or not anyone could discard (ruling 2023-09-01), every opponent losing it
/// together. Hopeless Nightmare and Arbiter of Woe print it of 2.
pub fn each_opponent_discards_a_card_and_loses_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_discards_a_card(g, item)?;
    g.end_sentence();
    g.each_opponent_loses_life(item.controller, N);
    Ok(())
}

/// "Each opponent discards a card" (CR 701.9, 101.4), and the opponents who couldn't, for a clause that follows: "for each
/// opponent who can't, ..." or "each opponent who can't ...". An opponent "can't" with no card in hand, or when nothing lets
/// this ability make them discard (CR 101.2: Tamiyo, Collector of Tales); that is judged before they discard, the discards
/// are made together, and the opponents who couldn't are returned in turn order. Aclazotz, Deepest Betrayal (draws for each) and
/// Entropic Battlecruiser (loses 3 life) print it.
pub fn each_opponent_discards_a_card_and_those_who_cant(g: &mut dyn Game, item: &StackItem) -> Result<Vec<PlayerId>, Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != you).collect();
    let cant: Vec<PlayerId> = opponents
        .iter()
        .copied()
        .filter(|&p| g.state().zone(Zone::hand(p)).is_empty() || !may_cause(&*g, you, p, CauseKind::Discard))
        .collect();
    each_opponent_discards_a_card(g, item)?;
    Ok(cant)
}

/// "[Source] deals N damage to target [thing]" (CR 120.3): the source of the resolving item deals N damage to its first
/// target, if that is still a legal target as it resolves (CR 608.2b); a source that has left its zone (sacrificed as a cost,
/// discarded, dead) deals it as it last existed (CR 113.7a, 608.2h). Which targets are allowed is the card's own spell or
/// ability. Lightning Bolt (any target, 3), Shock (2), Flametongue Kavu (creature, 4) and Hired Claw (opponent, 1) print it.
pub fn damage_first_target<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::damage_target(g, item, 0, N);
    Ok(())
}

/// "[Source] deals D damage to target [thing]. Scry N" (CR 120.3, 701.22, 608.2c): the damage, then the scry, which follows whatever
/// became of the damage (prevented, or none of it lethal). A spell or ability whose only target is illegal on resolution does neither
/// (CR 608.2b). Bolt of Keranos, Fateful End, Jaya's Greeting and Lightning Javelin (three, scry one), Jaya's Firenado (five, scry one),
/// Magma Jet (two, scry two), Iron Fist Pulverizer and Piercing Light (two, scry one) print it.
pub fn damage_first_target_then_scry<const D: u32, const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_first_target::<D>(g, item)?;
    scry(g, item, N)
}

/// "Whenever [some number of things happen], [source] deals that much damage to [target]" (CR 120.3, 603.2c): the number the trigger
/// carries, dealt to the ability's first target. All Will Be One (counters put) and Aether Revolt ({E} gained) print it.
pub fn damage_first_target_that_much(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::damage_target(g, item, 0, item.data[0]);
    Ok(())
}

/// "[Source] deals X damage to [target]" (CR 107.3a, 120.3), of a spell or of a "when you do" ability (CR 603.12): the X of the
/// resolving item, what was announced or paid for it, dealt to its first target by the source, as it last existed if it has left
/// (CR 113.7a, 608.2h). Electro, Assaulting Battery (target player), Leyline Tyrant ("that much damage to any target"), Yotia
/// Declares War ("that much damage to target creature or planeswalker"), Magma Pummeler ("that much damage to any target"), Fanning the Flames, Lava Burst and Devil's Play (any target) print it.
pub fn damage_first_target_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::damage_target(g, item, 0, u32::from(item.x));
    Ok(())
}

/// "[This] deals X damage to each of up to [N] targets" (CR 120.3, 601.2c): X is the value announced as the spell or ability was put on
/// the stack, the same for each target. Each target still legal as it resolves takes it, all dealt together (CR 608.2b, 120.2); a
/// target that has become illegal is left out. Fall of the Titans and Jeska, Thrice Reborn print it.
pub fn x_damage_to_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::damage_each_target(g, item, u32::from(item.x));
    Ok(())
}

/// "[Source] deals `N` damage to target [thing]. It deals `MORBID` damage instead if a creature died this turn" (CR 120.3, 608.2c, 700.4):
/// whether any creature died this turn, a token or an opponent's included, is looked at as the spell or ability resolves, and the first
/// target is dealt the one amount or the other. Which targets are allowed is the card's own. Brimstone Volley (any target, 3 or 5) and
/// Planetary Bombardment (creature, 2 or 4) print it.
pub fn damage_first_target_instead_if_a_creature_died<const N: u32, const MORBID: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if crate::history::creatures_died_this_turn(g, None) > 0 { damage_first_target::<MORBID>(g, item) } else { damage_first_target::<N>(g, item) }
}

/// "[Source] deals `N` damage to target creature. If that creature would die this turn, exile it instead" (CR 120.3, 614.1a, 611.2c,
/// 700.4): the replacement is the spell's own effect on the target for the turn, made before the damage and whether or not the damage
/// is dealt, so it also covers a death the damage does not cause; nothing if the target is no longer legal as the spell resolves
/// (CR 608.2b). The card lists `replacements::EXILE_INSTEAD_OF_DYING` first among its `granted_replacements`. Which targets are
/// allowed is the card's own. Feed the Flames (5), Pinecone Strike (3), Suplex (3), Wilt in the Heat (5) and Elspeth's Smite (3) print it.
pub fn damage_target_exile_if_it_would_die<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        crate::replacements::exile_if_it_would_die(g, item, 0, creature);
        crate::damage_target(g, item, 0, N);
    }
    Ok(())
}

/// "[Source] deals `A` damage to any target and `B` damage to any other target" (CR 120.3, 608.2b): the first two targets are dealt
/// their amounts together, each only if it is still legal as the spell resolves. Which targets are allowed is the card's own.
/// Arc Trail and Boulder Dash (2 and 1) and Explosive Welcome (5 and 3) print it.
pub fn damage_first_two_targets<const A: u32, const B: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hits: Vec<(ObjectId, Target, u32)> = [A, B]
        .into_iter()
        .enumerate()
        .filter(|&(slot, _)| g.target_legal(item, slot))
        .map(|(slot, amount)| (item.object, g.state().target(item, slot), amount))
        .collect();
    g.damage_together(&hits);
    Ok(())
}

/// "[Source] deals `N` damage to each creature. If a creature dealt damage this way would die this turn, exile it instead." One damage
/// event for every creature on the battlefield as the effect begins (CR 120.2b, 608.2c). The replacement is the source's own effect
/// (CR 611.2c, 614.1a) on each permanent actually dealt damage by it (CR 120.3): none for damage that was prevented, including a
/// permanent a redirection sent it to (CR 614.9). The recipient must be a creature when it would die, even if it was a planeswalker
/// when damaged. It covers any way the creature would die this turn, not only lethal damage (CR 700.4). The card lists
/// `replacements::CREATURE_EXILED_INSTEAD_OF_DYING` first among its `granted_replacements`. Anger of the Gods (3) and Crush the Weak
/// (2) print it.
pub fn damage_each_creature_exile_those_that_would_die<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let before = g.history().head() as usize;
    damage_each_creature(g, item, N);
    let dealt = crate::history::permanents_dealt_damage_by(g.history(), item.object, before);
    g.end_sentence();
    instruction(g, |g| {
        for creature in dealt {
            crate::replacements::exile_if_it_would_die(g, item, 0, creature);
        }
    });
    Ok(())
}

/// "It deals damage equal to its power to target [creature]" (CR 120.3, 608.2h): the ability's source dealing damage equal to its power
/// as the layers make it as the ability resolves, or as it last was on the battlefield when it was sacrificed as a cost (CR 113.7a);
/// nothing for a power of zero or less (CR 120.8) or a target that is no longer legal (CR 608.2b). Which targets are allowed is the
/// card's own. Voldaren Thrillseeker and Heartfire Immolator print it.
pub fn this_deals_damage_equal_to_its_power_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.chars(item.object).power.unwrap_or(0).max(0) as u32;
    crate::damage_target(g, item, 0, power);
    Ok(())
}

/// "[This permanent] deals damage equal to the number of `KIND` counters on it to [target]" (CR 120.3, 122.1): the counters on it as
/// the ability resolves, however they came there, or as it last was on the battlefield if it has left, sacrificed as a cost or not
/// (CR 113.7a, 608.2h); nothing with no such counter (CR 120.8) or to a target that is no longer legal (CR 608.2b). Which targets are
/// allowed is the card's own. Kilnmouth Dragon, Daru Stinger and Red Hulk (+1/+1), Heliophial (charge) and Voodoo Doll (pin) print it.
pub fn this_deals_damage_for_each_counter_on_it_to_first_target<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::ALL[KIND]).max(0) as u32;
    crate::damage_target(g, item, 0, counters);
    Ok(())
}

/// "Put a +1/+1 counter on [this creature], then it deals damage equal to its power to [target]" (CR 608.2c): the counter goes on first,
/// so it counts for the damage. A creature that has left the battlefield gets no counter and deals the power it last had there (CR 113.7a,
/// 608.2h; the Caldera Pyremaw ruling of 2025-11-17). Caldera Pyremaw and Captain Ripley Vance print it.
pub fn plus_one_counter_on_this_then_it_deals_its_power_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counter_on_this(g, item)?;
    g.end_sentence();
    this_deals_damage_equal_to_its_power_to_first_target(g, item)
}

/// "[When ...], that creature deals damage equal to its power to [any target / up to one target creature]" (CR 120.3, 608.2h):
/// that creature - the ability's subject, not its source - is the source of the damage, so its lifelink, deathtouch
/// and infect apply and a protection from creatures prevents it (ruling 2011-09-22, Warstorm Surge); its power is read as the
/// layers make it as the ability resolves, or as it last existed on the battlefield if it has left (CR 113.7a, 608.2h). A
/// power of zero or less deals nothing (CR 107.1b, 120.8); a target no longer legal, or none chosen for an "up to one" target,
/// is dealt nothing (CR 608.2b). Which targets are allowed, and which creature is the subject, are the card's own. Warstorm
/// Surge, Pyrogoyf, Thorin, Mountain King (its reflexive trigger), Be'lakor, the Dark Master and Flayer of the Hatebound print it.
pub fn that_creature_deals_damage_equal_to_its_power_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dealer) = item.subject else { return Ok(()) };
    let power = g.chars(dealer).power.unwrap_or(0);
    if power > 0 && g.target_legal(item, 0) {
        g.damage(dealer, g.state().target(item, 0), power as u32);
    }
    Ok(())
}

/// "It deals damage equal to the number of creatures you control to target [creature]" (CR 120.3, 608.2h): the creatures counted as
/// the ability resolves, so a creature sacrificed for its cost is not in the count (ruling 2025-04-04). Which targets
/// are allowed is the card's own. Stadium Headliner, Team Avatar and Jet, Freedom Fighter (an enters trigger) print it.
pub fn damage_first_target_by_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = crate::creatures_you_control(g, item.controller);
    crate::damage_target(g, item, 0, creatures as u32);
    Ok(())
}

/// "It deals X damage to target [creature], where X is the number of instant and sorcery cards in your graveyard" (CR 120.3, 608.2h):
/// the cards counted as the ability resolves, a creature card with an Adventure not among them (it is only a creature card outside the
/// stack, CR 716.4). Which targets are allowed is the card's own. Cyclops Electromancer and Warfire Javelineer print it.
pub fn damage_first_target_by_instant_and_sorcery_cards_in_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = instant_and_sorcery_cards_in_graveyard(g, item.controller);
    crate::damage_target(g, item, 0, cards as u32);
    Ok(())
}

/// "You may have it deal N damage to target [thing]" (CR 603.5, 120.3): the target is chosen as the ability is put on the stack,
/// and the controller chooses as it resolves whether the ability's source deals the damage. Nothing is asked once the target is illegal,
/// as the ability then doesn't resolve (CR 608.2b). Which targets are allowed is the card's own. Karplusan Wolverine (any target, 1),
/// Igneous Elemental (creature, 2), Sand Strangler (creature, 3) and Geistcatcher's Rig (creature with flying, 4) print it.
pub fn may_damage_first_target<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static ASK: Question = Question::new("DealDamage", "have it deal its damage to the target?", "", "Deal damage", "Don't").no_default();
    if ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        crate::damage_target(g, item, 0, N);
    }
    Ok(())
}

/// "Suspect up to one target creature" (CR 701.60a): the creature in target slot `SLOT`, if one was chosen and it is still a legal
/// target as this resolves (CR 608.2b); it becomes suspected, which gives it menace and "can't block" until it leaves the battlefield.
/// Suspecting a creature already suspected changes nothing. J. Jonah Jameson (slot 0) and Reasonable Doubt (slot 1, after the spell
/// it counters) print it.
pub fn suspect_target<const SLOT: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, SLOT) {
        g.suspect(creature);
    }
    Ok(())
}

/// "[Source] deals damage equal to that spell's mana value to any target" (CR 120.3, 202.3, 608.2h): the subject spell's mana value
/// as the ability resolves, or as it last was on the stack if it has left, an {X} in its cost counting as the X announced
/// (CR 202.3e); nothing for 0 or a target that is no longer legal (CR 608.2b). Which targets are allowed is the card's own. Thor,
/// God of Thunder and Breeches, the Blastmaker print it. A reflexive ability about a discarded card reads "that card's mana value" the
/// same way, where the discard put it, an {X} in its cost being 0 there: Narset of the Ancient Way and Fiery Encore print that.
pub fn damage_first_target_equal_to_the_spells_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(spell) = item.subject else { return Ok(()) };
    let amount = g.mana_value(spell);
    if amount > 0 {
        crate::damage_target(g, item, 0, amount);
    }
    Ok(())
}

/// "Target [player] reveals a card at random from their hand. [Source] deals damage equal to that card's mana value to that player"
/// (CR 701.9b, 701.20a, 202.3, 120.3): the card stays in the hand. With no card in hand nothing is revealed and no damage is dealt;
/// nothing if the first target is no longer legal (CR 608.2b). Planeswalker's Fury and Ignite Memories print it.
pub fn first_target_reveals_at_random_and_takes_its_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let shown = crate::cards_at_random_from_hand(g, player, 1);
    let Some(&card) = shown.first() else { return Ok(()) };
    g.reveal(player, &shown);
    g.end_sentence();
    g.damage(item.object, Target::Player(player), g.mana_value(card));
    Ok(())
}

/// "Counter target spell unless its controller pays {N}" (CR 701.6, 118.12): the spell that is the first target is countered
/// unless its controller pays the generic cost, which they may make mana for while asked; nothing if it is no longer a legal
/// target as this resolves (CR 608.2b). Which spells may be targeted is the card's own. Mana Leak ({3}), Daze ({1}) and Spell
/// Pierce ({2}) print it.
pub fn counter_first_target_unless_pays<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::counter_unless_pays(g, item, 0, generic(N as u32))?;
    Ok(())
}

/// "Counter target spell. Its controller loses N life." (CR 701.6, 119.3, 608.2h): the spell in the first target slot is countered,
/// and the player who controlled it on the stack loses N life, read before it is countered, so a stolen spell's controller loses
/// life and not its owner. A spell that can't be countered is still a legal target and its controller still loses life; a target
/// that is no longer legal does nothing at all (CR 608.2b). Undermine, Countersquall and Psychic Barrier print it.
pub fn counter_first_target_then_its_controller_loses_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let its_controller = g.controller(spell);
    g.counter(spell);
    g.end_sentence();
    g.lose_life(its_controller, N);
    Ok(())
}

/// "Counter target spell unless its controller pays {X}" (CR 107.3, 118.12a, 701.6): X as it was announced for this spell or ability, asked
/// even when it is 0 (`counter_unless_pays_x`). Logic Knot, Spectral Denial and Martyr of Frost print it.
pub fn counter_first_target_unless_pays_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::counter_unless_pays_x(g, item, 0, item.x)?;
    Ok(())
}

/// "Counter it unless that player pays {N}" (CR 118.12a, 701.6a) of the spell a trigger is about, asked of the player who cast it
/// (`triggers::about_the_spell_and_its_caster`), who may make mana for it while asked. Nether Void (3) and both abilities of
/// Chancellor of the Annex (1) print it.
pub fn counter_that_spell_unless_that_player_pays<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = item.subject.object() else { return Ok(()) };
    let payer = PlayerId(item.data[0] as u8);
    if !g.may_pay_worded(g.item_asker(item, payer), spell, Cost::mana(generic(N)), crate::countered_unless_paid(item.subject))? {
        g.counter(spell);
    }
    Ok(())
}

/// "Target player discards N cards": their choice (CR 701.9), the player being the first target. Nothing if that player is
/// no longer a legal target as it resolves (CR 608.2b): a modal spell whose other mode's target is still legal resolves
/// without it (Kolaghan's Command). Demonic Pact ("target opponent"), Kolaghan's Command and Armus, Skin of Evil print it.
pub fn target_player_discards<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        crate::discard_chosen(g, player, item.object, N)?;
    }
    Ok(())
}

/// "That player mills that many cards" (CR 701.17a): the player the trigger is about mills the amount it carries, whoever controls
/// the source. Mindcrank and The Master of Lake-town (the life lost) and The Weaver King (the damage dealt) print it.
pub fn that_player_mills_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = item.subject.player() {
        g.mill(player, item.data[0]);
    }
    Ok(())
}

/// "Target player mills N cards" (CR 701.17a): the player the item targeted first, if it is still a legal target as it resolves
/// (CR 608.2b). Breaking // Entering (eight), Ipnu Rivulet and Restless Reef (four), Masters & Councillors (three) and
/// Scavenger's Talent (two) print it.
pub fn target_player_mills<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.mill(player, N);
    }
    Ok(())
}

/// "Target player mills half their library, rounded down" (CR 701.17a, 107.1a): half the library as the spell resolves, so
/// cards drawn or added in response count; nothing if the player is no longer a legal target (CR 608.2b). Traumatize and the
/// Adventure Overture of Jidoor, Aristocratic Capital print it.
pub fn target_player_mills_half_rounded_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        let half = g.state().zone(Zone::library(player)).len() as u32 / 2;
        g.mill(player, half);
    }
    Ok(())
}

/// "Target opponent looks at the top N cards of your library and separates them into a face-down pile and a face-up pile. Put one
/// pile into your hand and the other into your graveyard" (CR 700.3, 608.2c-d, 115.1): the targeted opponent separates (CR 700.3a)
/// and the controller of the spell or ability chooses the pile that goes into hand (CR 608.2d). The face-up cards are revealed to
/// every player and a face-up pile that goes to hand is revealed as it moves (CR 701.20a); the face-down pile never is. An opponent
/// who has left the game, or an empty library, makes this do nothing (CR 608.2b). Fortune's Favor (four) and Atris (three) print it.
pub fn target_opponent_separates_top_n_you_keep_a_pile<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let Some(opponent) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let top = crate::top_of_library(g, you, N);
    if top.is_empty() {
        return Ok(());
    }
    let (face_down, face_up) = crate::choose::separate_face_down_and_face_up(g, opponent, item.object, top)?;
    let (keep, rest) = crate::choose::face_down_or_face_up_pile(g, you, item.object, face_down, face_up.clone())?;
    if keep == face_up {
        g.return_to_hand_revealed(&keep);
    } else {
        g.return_to_hand(&keep);
    }
    g.put_into_graveyard(&rest);
    Ok(())
}

/// "Mill N cards" (CR 701.17a): the top `N` cards of the controller's library, together; fewer from a smaller library, none from an
/// empty one. Aftermath Analyst, Dark Matter Manipulator, Paramecia Coloniex and Seedship Broodtender (when they enter), Awaken the
/// Honored Dead (chapter II) and Billowing Shriekmass print it (three).
pub fn you_mill<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, N);
    Ok(())
}

/// "Mill M cards, then draw D cards" (CR 701.17a, 121.1): the controller mills, then draws, whatever the mill found (an empty
/// library included). Inverted Iceberg (one, one), The Everflowing Well (two, two) and Theorix Charm (three, one) print it.
pub fn you_mill_then_draw<const MILL: u32, const DRAW: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.mill(item.controller, MILL);
    g.draw(item.controller, DRAW);
    Ok(())
}

/// "Target player mills N cards. Draw a card." (CR 701.17a, 121.1): the draw is the controller's, after the mill. Vessel of
/// Paramnesia (three) and Jace, Wielder of Mysteries (two) print it.
pub fn target_player_mills_then_draw<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_player_mills::<N>(g, item)?;
    g.end_sentence();
    draw_a_card(g, item)
}

/// "Discard any number of cards, then draw that many cards plus one" (CR 701.9, 121.1): the controller chooses how many as it
/// resolves, none included, the discards happen together, and the draw is one more than the cards actually discarded - a card a
/// replacement kept in the hand is not counted. Brass's Tunnel-Grinder (when it enters) and Colossus of the Blood Age (when it
/// dies) print it.
pub fn discard_any_number_then_draw_that_many_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let hand: Vec<ObjectId> = g.state().zone(Zone::hand(player)).to_vec();
    let chosen = crate::choose::select(g, player, item.object, Purpose::Discard, hand, crate::select::cards(crate::select::ANY_NUMBER))?;
    let discarded = if chosen.is_empty() { Vec::new() } else { g.discard_together(&chosen) };
    g.draw(player, discarded.len() as u32 + 1);
    Ok(())
}

/// "Each player mills N cards" (CR 701.17a, 101.4): every player in the game, the controller included, mills together, as one
/// instruction (`library::each_player_mills`). Syr Konrad, the Grim (one) and Sibsig Host (three) print it.
pub fn each_player_mills<const N: u32>(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    crate::library::each_player_mills(g, N);
    Ok(())
}

/// "Each opponent mills N cards" (CR 701.17a, 101.4): every opponent of the controller mills together, as one instruction.
/// Aether Syphon and Psychic Corrosion print it (two).
pub fn each_opponent_mills<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    each_opponent_of_mills(g, item.controller, N);
    Ok(())
}

/// "Each opponent mills [a number of] cards" (CR 701.17a, 101.4): every opponent of `player` mills `n` together, one event for
/// all of them, the number read once by the caller. Hope Estheim (the life you gained this turn) and Imperious Mindbreaker's
/// granted ability (its toughness) print it; `each_opponent_mills` is the printed number.
pub fn each_opponent_of_mills(g: &mut dyn Game, player: PlayerId, n: u32) {
    let mills: Vec<(PlayerId, u32)> = g.state().opponents(player).map(|p| (p, n)).collect();
    g.mill_together(&mills);
}

/// "You draw two cards and each player loses 2 life." (CR 121.1, 119.3, 101.4): the controller draws, then every player in
/// the game loses the life together, as one event, replaced in turn order from the active player. Impossible Choice's second mode and
/// The City on the Edge of Forever's chapter II print it.
pub fn draw_two_each_player_loses_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    each_player_loses_life::<2>(g, item)
}

/// "Each player loses `N` life" (CR 119.3, 101.4): every player still in the game, the controller among them, loses it together, as
/// one event, replaced in turn order from the active player. Maggot Carrier prints it with 1, Rabid Bloodsucker with 2 and
/// Howling Banshee with 3.
pub fn each_player_loses_life<const N: i32>(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    let losses: Vec<(PlayerId, i32)> = g.state().apnap().map(|player| (player, N)).collect();
    g.lose_life_together(&losses);
    Ok(())
}

/// "Destroy this [permanent]" (CR 701.8a) as an ability's whole effect: the source, unless it is a new object by then (CR 400.7).
/// Experimental Frenzy, Fasting ("when you draw a card") and Sandals of Abdallah ("when that creature dies this turn") print it.
pub fn destroy_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.destroy(item.object);
    Ok(())
}

/// "Sacrifice this [permanent]" (CR 701.21a): the ability's source, sacrificed by the ability's controller - by no one when
/// another player has gained control of it since. City of Traitors and Carnage, Crimson Chaos print it.
pub fn sacrifice_self(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.sacrifice(item.controller, &[item.object]);
    Ok(())
}

/// "Sacrifice a creature" as an instruction (CR 701.21a, 608.2d): the ability's controller chooses one they control, the source
/// itself included, and is not asked when there is only one. Spined Fluke, Kjeldoran Dead, Daemogoth
/// Woe-Eater, Daemogoth Titan and Servant of Volrath print it.
pub fn sacrifice_a_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::sacrifice_chosen(g, item.controller, item.object, 1, |chars| chars.is(CardType::Creature)).map(drop)
}

/// "The next spell you cast this turn can't be countered" (CR 611.2c, 601.2, 701.5a): an effect about the ability's
/// controller, which marks the next spell that player casts this turn as it is cast, before anyone has priority, and ends
/// with the turn if they cast none. Each activation is its own effect, so two before the next spell both apply to it.
/// Mistrise Village and Theorist's Proxy print it.
pub fn next_spell_cant_be_countered(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::NextSpellCantBeCountered, Duration::EndOfTurn);
    Ok(())
}

/// "Return up to two creature cards from your graveyard to your hand" (CR 400.3, 608.2d): not targeted, so the choice is made as the
/// spell or ability resolves - nothing is asked when the graveyard holds no creature card - and the cards chosen return together.
/// Gix's Command (its third mode) and Another Chance print it.
pub fn return_up_to_two_creature_cards_from_your_graveyard_to_your_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    let mut graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    graveyard.reverse();
    if !graveyard.iter().any(|&card| g.chars(card).is(CardType::Creature)) {
        return Ok(());
    }
    let taken = crate::choose::select(g, player, item.object, Purpose::PutIntoHand, graveyard, crate::select::creature_cards(crate::select::up_to(2)))?;
    g.return_to_hand(&taken);
    Ok(())
}

/// "Return up to N target [things] to their owners' hands" (CR 400.3, 608.2b): every target still legal as the spell or ability
/// resolves goes to its owner's hand together, as one event; one that is gone is left out and the others still return. Fight On!,
/// Pull from the Grave, Wail of War and Macabre Waltz (up to two creature cards), Rewrite History, Rydia's Return, Stray from History,
/// Sanguine Indulgence, Archenemy's Charm, Atlantis Attacks, Call Damage Control, Leave // Chance, Loamcrafter Faun, Enigma Thief and
/// The Theorist, Jace Beleren print it.
pub fn return_each_target_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.return_to_hand(&crate::targets::legal_objects(g, item));
    Ok(())
}

/// "Return this creature and [another] target creature [you control] to their owners' hands" (CR 400.3): the ability's own
/// source and the first target, together. A source that has left stays where it is and the target still returns; with its target
/// illegal the ability doesn't resolve (CR 608.2b); a creature may target itself. Coastal Wizard, Lady Sun, Snow Hound and
/// Wizard Mentor print it.
pub fn return_this_and_first_target_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut returned = vec![item.object];
    returned.extend(crate::targets::object(g, item, 0).filter(|&id| id != item.object));
    g.return_to_hand(&returned);
    Ok(())
}

/// "You may return a [permanent] you control to its owner's hand" (CR 608.2d): chosen as the ability resolves, not targeted, up to
/// one of the controller's permanents that `eligible` accepts. Whether one was returned, for the "If you do". Ambrosia
/// Whiteheart, Aviary Mechanic, Kefnet the Mindful and Temur Sabertooth print it.
pub fn may_return_one_you_control_to_hand(
    g: &mut dyn Game,
    item: &StackItem,
    eligible: impl Fn(&dyn Query, ObjectId) -> bool,
) -> Result<bool, Suspend> {
    let q: &dyn Query = g;
    let candidates: Vec<ObjectId> = q.permanents_of(item.controller).into_iter().filter(|&id| eligible(q, id)).collect();
    let rule = crate::select::cards(crate::select::up_to(1));
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::ReturnToHand, candidates, rule)?;
    g.return_to_hand(&chosen);
    Ok(!chosen.is_empty())
}

/// "Return two target cards from an opponent's graveyard to their hand. Destroy target [permanent]." (CR 608.2b, 608.2c): the
/// cards of the first two slots go to their owner's hand together, then the permanent of the third is destroyed. Each target
/// is judged for itself, so one that is gone stops neither of the others. Spurnmage Advocate (attacking creature) and Nullmage
/// Advocate (artifact or enchantment) print it.
pub fn return_first_two_targets_to_hand_and_destroy_the_third(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = [0, 1].into_iter().filter_map(|slot| crate::targets::object(g, item, slot)).collect();
    g.return_to_hand(&cards);
    crate::destroy_target(g, item, 2);
    Ok(())
}

/// "Destroy up to N target [things]" (CR 701.8, 608.2b, 101.4): every object target that is still legal, destroyed together,
/// so none is gone before another is destroyed. Force of Vigor and Armaggon, Future Shark print it.
pub fn destroy_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.destroy_all(&crate::targets::legal_objects(g, item));
    Ok(())
}

/// "Up to N target creatures can't block this turn" (CR 509.1b, 611.2a, 608.2b): each target still legal as the spell resolves
/// can't block until end of turn - an effect on the creature, not an ability it gains - all as one instruction; one that is gone
/// is left out. Untimely Malfunction's mode (one or two) and Daring Discovery (up to three, then discover) print it.
pub fn each_target_cant_block_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    instruction(g, |g| {
        for creature in crate::targets::legal_objects(g, item) {
            g.add_effect(item.object, creature, EffectKind::CantBlock, Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "Destroy it" (CR 701.8a) for a trigger about an object: the trigger's subject, if it is an object, destroyed even if the source has
/// left the battlefield by now (CR 603.7c, 400.7). Cryoshatter and Cracked Skull ("When enchanted creature is dealt damage, destroy it")
/// print it, and so does a delayed trigger (Rocket Launcher, Cockatrice's "destroy that creature at end of combat").
pub fn destroy_subject(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.destroy(it);
    }
    Ok(())
}

/// "Destroy it. It can't be regenerated" (CR 701.8a, 701.19c) for a trigger about an object: the trigger's subject, if it is an object.
/// Phyrexian Slayer and Phyrexian Reaper print it for the creature that blocked them, Toxin Sliver for the creature dealt damage.
pub fn destroy_subject_no_regen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(it) = item.subject {
        g.destroy_no_regen(it);
    }
    Ok(())
}

/// "Destroy target [thing]" (CR 701.8): the ability's first target.
pub fn destroy_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::destroy_target(g, item, 0);
    Ok(())
}

/// "Destroy target [thing]. It can't be regenerated." (CR 701.8, 701.19c): the ability's first target, if it is still legal (CR
/// 608.2b). Big Game Hunter, Dark Banishing, Putrefy, Terminate and Terror print it.
pub fn destroy_first_target_no_regen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::destroy_target_no_regen(g, item, 0);
    Ok(())
}

/// "Destroy target [thing]. It can't be regenerated. Draw a card." (CR 701.8, 701.19c, 121.1): the card is drawn whether or not
/// the target was destroyed (indestructible, shielded); with its only target gone the spell does nothing (CR 608.2b).
/// Execute and Annihilate print it.
pub fn destroy_first_target_no_regen_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_first_target_no_regen(g, item)?;
    draw_a_card(g, item)
}

/// "[It] deals N damage to any target. If it's a creature, it can't be regenerated this turn, and if it would die this turn,
/// exile it instead." (CR 611.2a, 614.1a, 701.19c): the creature the damage was dealt to, if it is one and still legal as the
/// spell resolves, gets both until end of turn. Disintegrate deals X; Carbonize deals 3.
pub fn damage_any_target_no_regen_and_exile_creature_if_it_dies(g: &mut dyn Game, item: &StackItem, amount: u32) -> Result<(), Suspend> {
    let target = g.state().target(item, 0);
    crate::damage_target(g, item, 0, amount);
    g.end_sentence();
    if let Target::Object(creature) = target
        && g.chars(creature).is(CardType::Creature)
    {
        instruction(g, |g| {
            g.add_effect(item.object, creature, EffectKind::CantBeRegenerated, Duration::EndOfTurn);
            crate::replacements::exile_if_it_would_die(g, item, 0, creature);
        });
    }
    Ok(())
}

/// "Destroy target [thing]. You gain N life." (CR 701.8, 119.3, 608.2b): the life is gained whether or not the target was
/// destroyed (indestructible, regenerated); with its only target illegal the spell does nothing at all, so no life is gained.
/// Grapple with Death (one), Sephiroth's Intervention (two), Eriette's Lullaby (two) and Radiant Strike (three) print it.
pub fn destroy_first_target_and_gain_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_first_target(g, item)?;
    gain_life(g, item, N)
}

/// "Destroy target [thing]. Its controller loses N life." (CR 701.8, 119.3, 608.2b, 608.2h): the controller is the one it had as the
/// spell or ability resolved, read before it is destroyed, and loses the life whether or not it was destroyed (indestructible); with its only
/// target illegal nothing happens. Despoil and Spreading Rot print it, and a loyalty ability of Liliana, Death Mage.
pub fn destroy_first_target_and_its_controller_loses<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(controller) = crate::targets::object(g, item, 0).map(|id| g.controller(id)) else { return Ok(()) };
    destroy_first_target(g, item)?;
    g.end_sentence();
    g.lose_life(controller, N);
    Ok(())
}

/// "Destroy target creature. Its owner gains N life." (CR 701.8, 108.3, 119.3, 608.2b): the owner, who may not be its controller, gains
/// the life whether or not the creature was destroyed (indestructible, regenerated); with its only target illegal the spell does
/// nothing. Path of Peace and Misfortune's Gain print it.
pub fn destroy_first_target_and_its_owner_gains<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(owner) = crate::targets::object(g, item, 0).map(|id| g.obj(id).owner) else { return Ok(()) };
    destroy_first_target(g, item)?;
    g.end_sentence();
    g.gain_life(owner, N);
    Ok(())
}

/// "Destroy target [thing]. Create a Treasure token." (CR 701.8, 111.10a): the Treasure is made whether or not the target was
/// destroyed (indestructible, regenerated); with its only target illegal the spell does neither (CR 608.2b). Crack Open, Deadly Derision
/// and Grim Bounty print it.
pub fn destroy_first_target_and_create_a_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_first_target(g, item)?;
    crate::tokens::create_a_treasure(g, item)
}

/// "Destroy target [thing]. Draw a card." (CR 701.8, 121.1, 608.2b): the card is drawn whether or not the target was destroyed
/// (indestructible, regenerated); with its only target illegal the spell does nothing at all, so no card is drawn. Aura Blast,
/// Bright Reprisal, Implode and Smash print it, and a loyalty ability of Garruk, Cursed Huntsman and of Nicol Bolas, the Deceiver.
pub fn destroy_first_target_and_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_first_target(g, item)?;
    g.end_sentence();
    draw(g, item, 1)
}

/// "Destroy target [thing]. Scry N" (CR 701.8, 701.22, 608.2c): the scry follows whether or not the target was destroyed (indestructible,
/// regenerated); with its only target illegal the spell does neither (CR 608.2b). Get the Point and Expose to Daylight (one), Guiding
/// Bolt and Artisan's Sorrow (two) print it.
pub fn destroy_first_target_then_scry<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_first_target(g, item)?;
    scry(g, item, N)
}

const TAKE_DAMAGE_INSTEAD: Question = Question::new(
    "TakeDamage",
    "take the damage instead of having it destroyed?",
    "Otherwise the target is destroyed",
    "Take the damage",
    "Let it be destroyed",
);

/// "Destroy target [permanent] unless its controller has [this] deal N damage to them" (CR 701.8, 118.12a, 608.2b): the target's
/// controller chooses as the ability resolves, only if the target is still legal; if they take the damage, the permanent is not
/// destroyed. The source of the damage is the object the ability came from, the spell or the creature (CR 608.2h). Lava Blister
/// (six) and Dwarven Driller (two) print it.
pub fn destroy_first_target_unless_its_controller_takes_damage<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(permanent);
    if ask_may(g, controller, item.object, Purpose::Ask(&TAKE_DAMAGE_INSTEAD))? {
        g.damage(item.object, Target::Player(controller), N);
    } else {
        destroy_first_target(g, item)?;
    }
    Ok(())
}

const MAY_DESTROY_TARGET: Question = Question::new("Destroy", "destroy the targeted permanent?", "", "Destroy it", "Don't destroy");

/// "You may destroy target [permanent]" (CR 701.8, 608.2b, 603.3d): the target is chosen as the ability goes on the stack and
/// the "may" is asked as it resolves, only if the first target is still legal. Aura Shards and Reclamation Sage print it.
pub fn may_destroy_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_DESTROY_TARGET))? {
        g.destroy(permanent);
    }
    Ok(())
}

const MAY_TAP_TARGET: Question = Question::new("Tap", "tap the targeted permanent?", "", "Tap it", "Don't tap");

/// "You may tap target [permanent]" (CR 701.26a, 608.2b, 603.3d): as `may_destroy_first_target`, the "may" asked as the ability
/// resolves, only if the first target is still legal. Octopus Umbra prints it.
pub fn may_tap_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_TAP_TARGET))? {
        g.tap(permanent);
    }
    Ok(())
}

/// "Destroy target [permanent]. Its controller creates a [token]" (CR 701.8, 608.2h): the ability's first target, its
/// controller read before the destroy, and the token created whether or not it was destroyed (indestructible, regenerated);
/// an illegal target creates nothing (CR 608.2b). Stroke of Midnight and Bovine Intervention print it.
pub fn destroy_and_its_controller_creates(g: &mut dyn Game, item: &StackItem, token: &'static CardDef) -> Result<(), Suspend> {
    destroy_then_its_controller_creates(g, item, token, true)
}

/// "Destroy target [permanent]. It can't be regenerated. Its controller creates a [token]" (CR 701.8, 701.19c, 608.2h):
/// `destroy_and_its_controller_creates` with a destroy a regeneration shield does not save. Pongify and Rapid
/// Hybridization print it.
pub fn destroy_no_regen_and_its_controller_creates(g: &mut dyn Game, item: &StackItem, token: &'static CardDef) -> Result<(), Suspend> {
    destroy_then_its_controller_creates(g, item, token, false)
}

fn destroy_then_its_controller_creates(g: &mut dyn Game, item: &StackItem, token: &'static CardDef, regenerable: bool) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(target);
    if regenerable {
        g.destroy(target);
    } else {
        g.destroy_no_regen(target);
    }
    g.end_sentence();
    crate::tokens::create(g, controller, token, 1)?;
    Ok(())
}

/// "Exile target [permanent]. Its controller creates a [token]" (CR 701.13a, 111.2, 608.2h): the ability's first target, its
/// controller read before the exile, and the token created whatever then becomes of what was exiled (a token, a commander); an
/// illegal target creates nothing (CR 608.2b). Resculpt, Ravenform, Crib Swap, Incongruity and Amphin Mutineer print it.
pub fn exile_and_its_controller_creates(g: &mut dyn Game, item: &StackItem, token: &'static CardDef) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let controller = g.controller(target);
    g.exile(target);
    g.end_sentence();
    crate::tokens::create(g, controller, token, 1)?;
    Ok(())
}

/// "{N}, Sacrifice this creature: Destroy target artifact or enchantment" (CR 602.2, 701.8, 118.3): the sacrifice is a
/// cost paid as the ability is activated and the destroy needs a target. Cathar Commando, Outland Liberator (and its back
/// face) and Shattered Acolyte print it with {1}, Kirk, Commanding Officer with {2}.
pub const fn sacrifice_to_destroy_artifact_or_enchantment(generic_mana: u8, text: &'static str) -> AbilityDef {
    ability(Cost::mana(generic(generic_mana as u32)).and(SACRIFICE_THIS), destroy_first_target, text)
        .targets(&[crate::targets::ARTIFACT_OR_ENCHANTMENT])
}

/// "Transform this [permanent]" (CR 701.27a): the ability's source, which does nothing if it has transformed since the
/// ability was put on the stack or, for a delayed ability, created (CR 701.27g). Aang, Swift Savior, Concealing Curtains,
/// Norman Osborn, Temple of the Dead and Aang, at the Crossroads's delayed ability print it.
pub fn transform_self(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.transform_by(item.object, item)
}

/// "Flip [this permanent]" (CR 710.4) as an ability's effect: a one-way process, so one that is flipped already stays as it is, and
/// one that has left the battlefield is a new object (CR 400.7) the ability doesn't flip. Rune-Tail, Kitsune Ascendant and Erayo,
/// Soratami Ascendant print it.
pub fn flip_self(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.flip(item.object);
    Ok(())
}

const MAY_FLIP_THIS: Question = Question::new("Flip", "flip this creature?", "", "Flip it", "Leave it");

/// "You may flip [this creature]" (CR 608.2d, 710.4): asked of the ability's controller as it resolves, and only while the source is
/// the permanent that triggered (CR 400.7) and is not flipped, as nothing would come of a yes. Faithful Squire, Cunning Bandit,
/// Budoka Pupil, Callow Jushi and Hired Muscle print it with `triggers::EACH_END_STEP` and
/// `two_or_more_counters_on_this::<{ CounterKind::Ki as usize }>` as its condition.
pub fn may_flip_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.obj(item.object).flipped && ask_may_this_card(g, item, Purpose::Ask(&MAY_FLIP_THIS))? {
        g.flip(item.object);
    }
    Ok(())
}

/// "If there are two or more [kind] counters on [this creature]" (CR 122.1, 603.4), `KIND` being `CounterKind::X as usize`: a
/// triggered ability's intervening "if", asked as it would trigger and again as it resolves, then of the source as it last
/// existed on the battlefield (CR 608.2h). The flip cards that gain ki counters print it.
pub fn two_or_more_counters_on_this<const KIND: usize>(q: &dyn Query, asker: &Asker) -> bool {
    q.obj(asker.source).counters(CounterKind::ALL[KIND]) >= 2
}

/// "When [this] dies, return it to the battlefield flipped" (CR 110.5b, 710.2, 603.10a): the card it became in the graveyard, if it is
/// still there (CR 400.7e), under the control of the ability's controller, as the text names nobody else (CR 110.2a) - each card of a
/// merged permanent (CR 731.3c). Homura, Human Ascendant prints it.
pub fn return_it_flipped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in g.found_all_after_move(item.object) {
        g.put_onto_battlefield_flipped(card, item.controller)?;
    }
    Ok(())
}

/// "When [this] dies, return it to the battlefield tapped and transformed under its owner's control" (CR 712.11a): the card
/// it became in the graveyard, if it is still there (CR 400.7e); a permanent that is not a double-faced card (a copy of one)
/// has no back face and stays in the graveyard. The trigger looks back (CR 603.10a). Aclazotz, Deepest Betrayal and Ojer
/// Axonil, Deepest Might print it.
pub fn return_it_tapped_and_transformed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    return_it_tapped_and_transformed_with_counters(g, item, &[])
}

/// `return_it_tapped_and_transformed`, each card entering with `counters` as well (CR 122.6, 614.1c): they are part of how it
/// enters, so a replacement of counters applies to them. Ojer Pakpatiq, Deepest Epoch's "with three time counters on it".
pub fn return_it_tapped_and_transformed_with_counters(g: &mut dyn Game, item: &StackItem, counters: &[(CounterKind, i32)]) -> Result<(), Suspend> {
    return_it_transformed_under_its_owners_control(g, item, true, counters)
}

/// "When [this] dies, return it to the battlefield transformed under its owner's control" (CR 712.11a): untapped, otherwise as
/// `return_it_tapped_and_transformed`, whose body it shares: which cards are found, whose control each returns under and which
/// can't return transformed are decided there once. Edgar, Charmed Groom prints it.
pub fn return_it_transformed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    return_it_transformed_under_its_owners_control(g, item, false, &[])
}

/// "When this creature dies, return it to the battlefield transformed under your control" (CR 712.11a, 110.2a): as
/// `return_it_transformed`, but under the ability's controller, whoever owns the card. Harvest Hand and Golden Guardian print it.
pub fn return_it_transformed_under_your_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in g.found_all_after_move(item.object) {
        g.put_onto_battlefield_transformed(card, item.controller, false)?;
    }
    Ok(())
}

/// "Return [this card] to the battlefield transformed under your control attached to target [player or permanent]" (CR 712.11a,
/// 303.4i): the card this permanent became as it left, if it is still there (CR 400.7), enters as the Aura on its back face,
/// attached to the first target. Nothing if that target is no longer legal (CR 608.2b), and the card stays where it is if the
/// Aura can't enchant the target. Accursed Witch and Vengeful Strangler print it.
pub fn return_it_transformed_attached_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let host = match (crate::targets::object(g, item, 0), crate::targets::player(g, item, 0)) {
        (Some(permanent), _) => Target::Object(permanent),
        (None, Some(player)) => Target::Player(player),
        (None, None) => return Ok(()),
    };
    for card in g.found_all_after_move(item.object) {
        g.put_onto_battlefield_transformed_attached(card, item.controller, host)?;
    }
    Ok(())
}

fn return_it_transformed_under_its_owners_control(g: &mut dyn Game, item: &StackItem, tapped: bool, counters: &[(CounterKind, i32)]) -> Result<(), Suspend> {
    // Each card of a merged permanent (CR 731.3c), of which only a double-faced one returns (CR 712.11a).
    for card in g.found_all_after_move(item.object) {
        let owner = g.obj(card).owner;
        g.put_onto_battlefield_transformed_with_counters(card, owner, tapped, counters)?;
    }
    Ok(())
}

/// "Exile it" for a "when this dies" ability: the card the permanent became in the graveyard, if it is still there (CR 400.7e) -
/// each card of a merged permanent, exiled together (CR 731.3c, 101.4). The objects now in exile; a replacement may have sent one
/// elsewhere. Ancient Adamantoise, Cavalier of Thorns, Paramecia Coloniex and Serra Paragon print it.
pub fn exile_what_it_became(g: &mut dyn Game, left: ObjectId) -> Vec<ObjectId> {
    let cards = g.found_all_after_move(left);
    g.exile_all(&cards).into_iter().filter(|&c| g.obj(c).zone.is(ZoneKind::Exile)).collect()
}

/// "Exile it" of an ability whose card remembers what it exiled ("... exiled with this artifact"; CR 607.2a): the cards the permanent
/// the trigger is about (its subject) became in the graveyard, every card of a merged permanent together (CR 731.3c), if they are
/// still there (CR 400.7e), exiled with the ability's source. One that left the graveyard first, or never reached it (Rest in Peace),
/// is not exiled with it. Bag of Devouring, Chaos Shrine's Black Crystal, Serpent's Soul-Jar and Shelob, Dread Weaver print it.
pub fn exile_what_it_became_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(left) = item.subject else { return Ok(()) };
    let cards: Vec<ObjectId> = g.found_all_after_move(left).into_iter().filter(|&card| g.obj(card).zone.is(ZoneKind::Graveyard)).collect();
    g.exile_with(&cards, g.linked(item), false);
    Ok(())
}

/// "Return it to the battlefield under its owner's control" for a "when this dies" ability: the card the permanent became in the
/// graveyard, if it is still there (CR 400.7e) - each card of a merged permanent, together (CR 731.3c, 101.4) - tapped if
/// `tapped`, each entering with `counters` (CR 122.6). The permanents that entered; a replacement may have kept one out. Hellcat,
/// Retched Wretch, Pain 101, Unstoppable Slasher, Wave of Rats, persist and undying print it.
pub fn return_what_it_became(g: &mut dyn Game, left: ObjectId, tapped: bool, counters: &[(CounterKind, i32)]) -> Result<Vec<ObjectId>, Suspend> {
    let cards: Vec<(ObjectId, PlayerId, bool)> = g.found_all_after_move(left).into_iter().map(|c| (c, g.obj(c).owner, tapped)).collect();
    if cards.is_empty() {
        return Ok(Vec::new());
    }
    Ok(g.put_all_onto_battlefield_with_counters(&cards, counters)?.into_iter().filter(|&c| g.is_on_battlefield(c)).collect())
}

/// "Return that card to the battlefield under your control" about a permanent that left the battlefield: as `return_what_it_became`,
/// but every card enters under `controller`, whoever owns it (CR 110.2a). Adarkar Valkyrie, Kaya's Ghostform, Prince of Thralls and,
/// with a finality counter, Meathook Massacre II print it.
pub fn return_what_it_became_under(g: &mut dyn Game, left: ObjectId, controller: PlayerId, counters: &[(CounterKind, i32)]) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId, bool)> = g.found_all_after_move(left).into_iter().map(|card| (card, controller, false)).collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield_with_counters(&cards, counters)?;
    }
    Ok(())
}

/// "When [this] dies, return it to the battlefield. It's [what it says]" (CR 110.2a, 400.7, 603.10a, 614.12): the card the permanent
/// became in the graveyard, if it is still there, enters as `what` says it is. It enters under the control of the ability's
/// controller, whoever owns it, as the text names nobody else. A token has ceased to exist and is not found (CR 111.7). Each card
/// of a merged permanent returns, together (CR 731.3c). One returned as an Aura is put on something its controller chooses as it
/// enters, and stays in the graveyard with nothing it could enchant (CR 303.4f, 303.4g). Bronzehide Lion, Old-Growth Troll, Harold
/// and Bob, First Numens (Auras), Tom, Bert, and William (an artifact) and Princess Yue (a land) print it.
pub fn return_it_as(g: &mut dyn Game, item: &StackItem, what: &'static EntersAs) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = g.found_all_after_move(item.object).into_iter().map(|c| (c, item.controller)).collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield_becoming(&cards, item, what, &[])?;
    }
    Ok(())
}

/// "Return it to the battlefield tapped under its owner's control" as a "when this dies" ability's effect (CR 110.2a, 400.7,
/// 603.10a): the card the permanent became in the graveyard, each card of a merged permanent together (CR 731.3c); a token has
/// ceased to exist, so there is nothing to return. Pain 101, Perigee Beckoner, Vincent's Limit Break and Fake Your Own Death
/// print it.
pub fn return_it_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    return_what_it_became(g, item.object, true, &[])?;
    Ok(())
}

/// "Exile target creature you control, then return that card to the battlefield under its owner's control with a +1/+1
/// counter on it." (CR 400.7: a new object; CR 122.6: it enters with the counter; CR 111.7: a token exiled this way ceases to
/// exist and does not return.) Nothing happens if the target is no longer legal (CR 608.2b). Each card of a merged permanent
/// returns, together, each with its counter (CR 731.3c). Daydream and Lilysplash Mentor print it.
pub fn exile_target_then_return_with_a_plus_one_counter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let returning: Vec<(ObjectId, PlayerId, bool)> = g
        .exile_all(&[creature])
        .into_iter()
        .filter(|&c| !g.obj(c).token && g.obj(c).zone.is(ZoneKind::Exile))
        .map(|c| (c, g.obj(c).owner, false))
        .collect();
    if !returning.is_empty() {
        g.put_all_onto_battlefield_with_counters(&returning, &[(CounterKind::PlusOne, 1)])?;
    }
    Ok(())
}

/// "You may untap this [permanent]", asked as the ability resolves (CR 608.2d, 701.26): a question the controller answers yes or
/// no, and a yes untaps the source. Nothing is asked while it can't be untapped - already untapped, or gone. Nettle
/// Sentinel and Merrow Levitator print it.
pub fn may_untap_this_if_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Untap", "untap it?", "", "Untap", "Leave it tapped");
    if g.can_untap(item.object) && ask_may(g, item.controller, item.object, Purpose::Ask(&QUESTION))? {
        g.untap(item.object);
    }
    Ok(())
}

/// "That [permanent] doesn't untap during its controller's next untap step" (CR 502.3, 611.2a): as
/// `target_doesnt_untap_during_its_controllers_next_untap_step`, for the permanent the trigger is about, if it is still on the
/// battlefield (CR 400.7). Vorinclex, Voice of Hunger and Winter's Night print it.
pub fn that_permanent_doesnt_untap_during_its_controllers_next_untap_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(permanent) = item.subject
        && g.is_on_battlefield(permanent)
    {
        g.add_effect(item.object, permanent, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

/// "You may pay [cost]. If you do, untap this [permanent]" (CR 608.2c, 701.26).
/// Brass Man and Mana Vault print this; the payment is offered even if the source has left.
pub fn may_pay_to_untap_self(g: &mut dyn Game, item: &StackItem, payment: Cost) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("UntapSource", "pay {cost} to untap {subject}?", "", "Pay {cost}", "Decline");
    let paid = g.may_pay(g.item_asker(item, item.controller), item.object, payment, &QUESTION)?;
    g.end_sentence();
    if paid && crate::targets::permanent(g, item.object) {
        g.untap(item.object);
    }
    Ok(())
}

/// "You may pay {3}. If you do, untap target permanent" (CR 118.12, 608.2b, 608.2c, 701.26).
/// Hematite Talisman and Onyx Talisman print this. The sole target was checked when resolution began;
/// mana abilities used to pay can change its legality or remove its incarnation before the untap.
pub fn may_pay_three_to_untap_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost} to untap target permanent?", "", "Pay {cost}", "Decline");
    let paid = g.may_pay(g.item_asker(item, item.controller), item.object, cost("{3}"), &QUESTION)?;
    g.end_sentence();
    if paid {
        if let Target::Object(target) = g.state().target(item, 0) {
            g.untap(target);
        }
        g.end_sentence();
    }
    Ok(())
}

/// "You may untap target [permanent]" (CR 608.2d, 701.26b): asked as the trigger resolves, and the target is untapped only on a yes.
/// Beacon Hawk (a creature) and Dross Scorpion (an artifact) print it.
pub fn may_untap_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Untap", "untap the target?", "", "Untap", "Leave it as it is");
    if ask_may(g, item.controller, item.object, Purpose::Ask(&QUESTION))? {
        untap_targets(g, item)?;
    }
    Ok(())
}

/// "Sacrifice this creature unless you pay {1} for each card in your hand" (CR 118.12a, 608.2c, 701.21a): the hand is counted as the
/// ability resolves; with an empty hand the payment is {0}, which the player still chooses to pay (CR 118.5). Megatherium prints it
/// as it enters and Extravagant Spirit at its controller's upkeep.
pub fn sacrifice_this_unless_pay_one_for_each_card_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let hand = crate::cards_in_hand(g, item.controller) as u32;
    sacrifice_this_unless_pay(g, item, Cost::mana(generic(hand)))
}

/// "Sacrifice this [permanent] unless you pay [cost]" (CR 608.2c, 701.21a, 118.1): the resolving ability's controller pays
/// `payment` or sacrifices the source. Arcades Sabboth, Circling Vultures and Phantasmal Forces
/// print it at the beginning of their controller's upkeep.
pub fn sacrifice_this_unless_pay(g: &mut dyn Game, item: &StackItem, payment: Cost) -> Result<(), Suspend> {
    static QUESTION: Question = Question::new("Pay", "pay {cost}?", "If you don't, sacrifice {subject} if you control it", "Pay {cost}", "Don't pay").no_default();
    if !g.may_pay(g.item_asker(item, item.controller), item.object, payment, &QUESTION)? {
        g.sacrifice(item.controller, &[item.object]);
    }
    Ok(())
}

/// "At the beginning of your upkeep, sacrifice this unless you sacrifice a land" (CR 118.12, 701.21a): any land its controller
/// controls pays, a land token too; a player with no land is not asked, and the permanent goes. Bog Elemental, The Gitrog Monster
/// and Territorial Dispute print it.
pub fn sacrifice_this_unless_you_sacrifice_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_this_unless_pay(g, item, sacrifice(1, crate::targets::filters::land))
}

/// "Sacrifice this [permanent] unless you discard a card" (CR 118.12a, 701.21a): `sacrifice_this_unless_pay` with any card of the hand. A
/// player with no card in hand is not asked, and the permanent goes. Masticore and Solitary Confinement print it.
pub fn sacrifice_this_unless_you_discard_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    sacrifice_this_unless_pay(g, item, discard_cards(1))
}

/// "You may pay {X}. When you do, ..." (CR 107.3f, 118.12, 603.12): the ability's controller chooses X as they pay it, 0 included;
/// paying it, whatever X, is doing it, and the reflexive ability (the card's first `delayed` one) triggers carrying X and `subject`,
/// its targets chosen as it goes on the stack. Declining is not doing it: nothing triggers. Electro, Assaulting Battery,
/// Tester of the Tangential, Fire Lord Sozin and Wildborn Preserver print it; `question` is the card's own wording of the payment.
pub fn may_pay_x_then_when_you_do(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, question: &'static Question, subject: Target) -> Result<(), Suspend> {
    let you = item.controller;
    if let Some(x) = g.may_pay_x(g.item_asker(item, you), item.object, cost("{X}"), PayX::ANY, question)? {
        let this = g.card_id(card);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), subject, x);
    }
    Ok(())
}

/// "You may pay [cost]. When you do, ..." (CR 118.12, 603.12): paying is doing it, and the reflexive ability (the card's first
/// `delayed` one) triggers then, its targets chosen as it goes on the stack; with none to choose it is simply removed (CR 603.3d),
/// the payment staying paid. Declining pays nothing and triggers nothing. Ant-Man, Colony Commander, Ty Lee, Artful Acrobat,
/// Passenger Ferry, Zoraline, Cosmos Caller, Speed, Young Avenger, Weapons Vendor, Lich's Relic and Sylvia Tilly, Joy of
/// Discovery print it, and with energy as the cost Voltstorm Angel, Cyclops Superconductor, Saheeli, Radiant Creator, The Motherlode,
/// Excavator and Blaster Hulk; `question` is the card's own wording of the payment.
pub fn may_pay_then_when_you_do(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, payment: Cost, question: &'static Question) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, payment, question)? {
        let this = g.card_id(card);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

/// "When this creature dies, you may exile it. If you do, ..." (CR 608.2d, 118.12, 400.7): the player is asked only while the
/// card the creature became in the graveyard (CR 400.7; each card of a merged permanent, CR 731.3c) is still there - an option
/// that cannot be carried out cannot be chosen (CR 608.2d) - and then it is exiled. Returns whether the player chose to, which is
/// what "if you do" asks (CR 118.12); false when they could not be asked or declined. Greenwarden of Murasa and Cavalier of
/// Thorns print it; `question` is the card's own wording of the choice, and the "if you do" effect stays with the card.
pub fn may_exile_it(g: &mut dyn Game, item: &StackItem, question: &'static Question) -> Result<bool, Suspend> {
    let chose = ask_to_exile_it(g, item, question)?;
    if chose {
        exile_what_it_became(g, item.object);
    }
    Ok(chose)
}

/// The asking half of `may_exile_it`: whether the player was asked, which is only while the card the creature became is still in
/// the graveyard (CR 608.2d, 400.7), and chose to exile it.
fn ask_to_exile_it(g: &mut dyn Game, item: &StackItem, question: &'static Question) -> Result<bool, Suspend> {
    if g.found_all_after_move(item.object).is_empty() {
        return Ok(false);
    }
    ask_may(g, item.controller, item.object, Purpose::Ask(question))
}

/// "When this creature dies, you may exile it. When you do, ..." (CR 603.12): the card it became in the graveyard (CR 400.7; each
/// card of a merged permanent, CR 731.3c) is exiled (`may_exile_it`), and only if one really was does the reflexive ability (the
/// card's first `delayed` one) trigger. Its targets are chosen as it goes on the stack, so the exiled card is not among the cards
/// in the graveyard then. Paramecia Coloniex and Sandbender Scavengers print it; `question` is the card's own wording of the choice.
pub fn may_exile_it_when_you_do(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, question: &'static Question) -> Result<(), Suspend> {
    if !ask_to_exile_it(g, item, question)? {
        return Ok(());
    }
    if !exile_what_it_became(g, item.object).is_empty() {
        let this = g.card_id(card);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

/// "Whenever another nontoken creature [you control] dies, you may exile it. If you do, ..." (CR 608.2d, 118.12): `may_exile_it` of
/// the creature the trigger is about (`StackItem::subject`), not of the ability's own source. The objects now in exile, each card of
/// a merged permanent (CR 731.3c), which "that card" means; none when the player declined or the card had left the graveyard (CR
/// 400.7), and then nothing follows. Nightmare Shepherd, Brenard, Ginger Sculptor and Myrkul, Lord of Bones print it.
pub fn may_exile_that_creature(g: &mut dyn Game, item: &StackItem) -> Result<Vec<ObjectId>, Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(Vec::new()) };
    if g.found_all_after_move(creature).is_empty() || !ask_may(g, item.controller, item.object, Purpose::Optional)? {
        return Ok(Vec::new());
    }
    Ok(exile_what_it_became(g, creature))
}

/// "Untap it" or "Untap that [permanent]" (CR 701.26b): the permanent the trigger is about (`StackItem::subject`); one that has left
/// the battlefield by now is a new object, and nothing happens (CR 400.7). Amulet of Vigor and Tiller Engine print it.
pub fn untap_the_subject(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = item.subject.object() {
        g.untap(permanent);
    }
    Ok(())
}

/// "Untap this [permanent]" (CR 701.26): the ability's source. Basalt Monolith and Grim Monolith print it.
pub fn untap_self(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.untap(item.object);
    Ok(())
}

const UNTAP_THIS: Question = Question::new("Untap", "untap it?", "", "Untap", "Leave it tapped");

/// "You may untap this [permanent]" (CR 608.2d, 701.26b): asked of the ability's controller as it resolves, and not at all once
/// the permanent has left (CR 400.7). Blasting Station, Grinding Station and Salvaging Station print it.
pub fn may_untap_self(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object) && ask_may(g, item.controller, item.object, Purpose::Ask(&UNTAP_THIS))? {
        g.untap(item.object);
    }
    Ok(())
}

/// "Tap [those permanents]" for text that goes on to speak of the number "tapped this way" (CR 701.26a): taps them together
/// and answers how many really became tapped, read from the history, so one that was tapped already or that nothing could tap is
/// not counted. Angel's Trumpet and Monsoon print it.
pub fn tap_and_count(g: &mut dyn Game, permanents: &[ObjectId]) -> u32 {
    let before = g.history().head() as usize;
    g.tap_together(permanents);
    let tapped = |r: &&Record| matches!(r.event, Event::Tapped { permanent, .. } if permanents.contains(&permanent));
    g.history().all()[before..].iter().filter(tapped).count() as u32
}

/// "You may play an additional land this turn." (CR 305.2) as a spell's or ability's whole effect: until end of turn, and
/// cumulative with other effects that do the same. Plant Beans, Till and Tend and Azusa's Many Journeys print it.
pub fn play_an_additional_land_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.additional_land_plays(item, 1);
    Ok(())
}

/// "Untap all lands you control" (CR 701.26b): every land the ability's controller controls as it resolves, with no choice.
/// Emrakul, the Exigent Doom's cast trigger and Zacama, Primal Calamity's enters trigger print it.
pub fn untap_all_lands_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    g.untap_together(&lands);
    Ok(())
}

/// "Untap all creatures you control" (CR 701.26b): every creature the ability's controller controls as it resolves, with no
/// choice, untapped together (CR 101.4). Merciful Mandate and Sky Hussar print it.
pub fn untap_all_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.untap_together(&creatures);
    Ok(())
}

/// "Untap all creatures that attacked this turn. After this main phase, there is an additional combat phase followed by an
/// additional main phase" (CR 701.26b, 508.1, 500.8): Relentless Assault, Fury of the Horde, Own the Day and Waves of
/// Aggression. The untap is
/// [`untap_creatures_that_attacked_this_turn`]; the phases follow this individual main phase, and only while a main phase is
/// underway (CR 500.8): cast from a non-main step, they add nothing.
pub fn untap_attackers_then_add_combat_and_main_phases(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    untap_creatures_that_attacked_this_turn(g);
    g.end_sentence();
    add_combat_and_main_after_this_main_phase(g);
    Ok(())
}

/// "Untap all nonland permanents you control" (CR 701.26b): everything the ability's controller controls as it resolves that is
/// not a land, with no choice, untapped together (CR 101.4). Paradox Engine and Unstoppable Plan print it.
pub fn untap_all_nonland_permanents_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let nonland: Vec<ObjectId> =
        g.permanents_of(item.controller).into_iter().filter(|&id| !g.chars(id).is(CardType::Land)).collect();
    g.untap_together(&nonland);
    Ok(())
}

/// "Put a +1/+1 counter on each of up to N target creatures" (CR 122.1, 601.2c, 608.2b): on every target of the ability that is still
/// legal as it resolves, put on together (CR 101.4), so a "one or more" ability triggers once. Agent Bishop, Man in Black, White
/// Widow, Free Agent and Predictive Preparations (one or two targets) print it; `support::support` is it for the keyword action.
pub fn plus_one_counter_on_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::counters::one_on_each_target::<{ CounterKind::PlusOne as usize }>(g, item)
}

/// "Tap target [permanent]. Put `N` stun counters on it." (CR 701.26a, 122.1d): the counter goes on whether or not the
/// permanent was untapped, so a tapped one gets it too; an illegal target does nothing (CR 608.2b). The target filter stays with
/// each card ("up to one" included). With 1 counter: Loch Mare's second ability, Sygg's Command's fourth mode, Champions of the
/// Shoal, Consider the Prime Directive's Observe, Deluge Virtuoso, Floodpits Drowner and Utrom Scientists. With 2: Kaito, Bane of Nightmares and Lodestone Needle.
pub fn tap_and_stun<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = crate::targets::object(g, item, 0) {
        g.tap(permanent);
        g.add_counters(permanent, CounterKind::Stun, N);
    }
    Ok(())
}

/// "Tap [up to N] target creatures. Put a stun counter on each of them." (CR 701.26a, 122.1d, 608.2b): the targets still legal as it
/// resolves are tapped together, then each gets its counter together (CR 101.4), an already tapped one included; with none chosen it
/// does nothing. Rime Chill, Out Cold, Seasoned Cryomancer's reflexive trigger and Hapatra, the Desert Frost print it.
pub fn tap_and_stun_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = crate::targets::legal_objects(g, item);
    g.tap_together(&creatures);
    let puts: Vec<(ObjectId, CounterKind, i32)> = creatures.into_iter().map(|creature| (creature, CounterKind::Stun, 1)).collect();
    g.add_counters_together(&puts);
    Ok(())
}

/// "Tap [up to one] target creature and put a stun counter on it. Draw a card." (CR 701.26a, 122.1d, 121.1): Cryogenic Stasis and Consider the Prime Directive.
pub fn tap_and_stun_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tap_and_stun::<1>(g, item)?;
    draw(g, item, 1)
}

/// "Tap all lands target player controls" (CR 701.26a, 101.4): every land the first target controls as the effect is carried
/// out, tapped together; one already tapped stays tapped. Nothing if the target is no longer legal (CR 608.2b). Mana Short and
/// Mistbind Clique print it.
pub fn tap_all_lands_first_target_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        let lands: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
        g.tap_together(&lands);
    }
    Ok(())
}

/// "Tap all creatures your opponents control" (CR 701.26a, 101.4): every creature each opponent of the resolving item's
/// controller controls as the effect is carried out, tapped together; an already-tapped one stays tapped. Cryptic Command,
/// Ultimecia, Temporal Threat and Summon: Alexander (Crystal Fragments' back face) print it.
pub fn tap_each_creature_opponents_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && opponents.contains(&g.controller(id)))
        .collect();
    g.tap_together(&creatures);
    Ok(())
}

/// "All creatures defending player controls" (CR 508.5, 509.1a): every creature controlled now by the player `attacker` attacks or attacked
/// last (`Query::defending_player`: the controller of an attacked planeswalker, the protector of an attacked battle), and no other
/// opponent's; none if it has never attacked. Torrent Elemental taps them and Jangling Automaton untaps them.
pub fn creatures_defending_player_controls(q: &dyn Query, attacker: ObjectId) -> Vec<ObjectId> {
    let Some(defending) = q.defending_player(attacker) else { return Vec::new() };
    q.permanents_of(defending).into_iter().filter(|&id| q.chars(id).is(CardType::Creature)).collect()
}

/// "Tap [up to N] target [permanents]. They don't untap during their controller's next untap step." (CR 701.26a, 502.3, 611.2a,
/// 608.2b): the targets still legal are tapped together, then each is held tapped through the next untap step of whoever controls
/// it as that step comes, one already tapped included; with none chosen it does nothing.
/// Frost Lynx, Frost Titan (any permanent), Stensia Innkeeper (a land) and other creatures print it as an enters ability.
/// Tamiyo, Compleated Sage (up to one artifact or creature), Tamiyo, Field Researcher (up to two nonland permanents), Chilling
/// Grasp, Permafrost Trap, Snow Day and Frostveil Ambush (up to two creatures), Ojutai's Breath and Abominable Treefolk (one creature) and Berg Strider (if snow
/// mana was spent) print it.
pub fn tap_and_keep_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = crate::targets::legal_objects(g, item);
    tap_these_and_keep_them_tapped(g, item, &permanents);
    Ok(())
}

/// "Tap [these permanents]. They don't untap during their controllers' next untap steps." (CR 701.26a, 502.3, 611.2a): the
/// permanents the card gathers are tapped together, then each is held tapped through the next untap step of whoever controls
/// it as that step comes, one already tapped included. Breaching Leviathan (all nonblue creatures) and Dragon Turtle (itself
/// and its target) print it; `tap_and_keep_tapped` does it to the targets.
pub fn tap_these_and_keep_them_tapped(g: &mut dyn Game, item: &StackItem, permanents: &[ObjectId]) {
    g.tap_together(permanents);
    g.end_sentence();
    instruction(g, |g| {
        for &permanent in permanents {
            g.add_effect(item.object, permanent, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
        }
    });
}

/// "Tap all other creatures" (CR 701.26a): every creature on the battlefield but this one, whoever controls it, tapped
/// together. Shrieking Mogg and Thundermare print it.
pub fn tap_all_other_creatures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature))
        .collect();
    g.tap_together(&creatures);
    Ok(())
}

/// "Tap all creatures target player controls" (CR 701.26a, 115.1): every creature the chosen player controls as the effect
/// resolves, tapped together; nothing if the player is no longer legal (CR 608.2b). Tempest Caller (an opponent) and Dawnglare
/// Invoker (a player) print it.
pub fn tap_all_creatures_target_player_controls(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else {
        return Ok(());
    };
    let creatures: Vec<ObjectId> =
        g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    g.tap_together(&creatures);
    Ok(())
}

/// "Tap [N] target [permanents]" (CR 701.26a, 608.2b): each target that is still legal as the ability resolves. Divining
/// Duelist (as a mode), Quake, Agent of S.H.I.E.L.D., Raft Security Officer, Rimefur Reindeer and Berg Strider (with no snow mana spent) print it.
pub fn tap_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = crate::targets::legal_objects(g, item);
    g.tap_together(&permanents);
    Ok(())
}

/// "Untap [N] target [permanents]" (CR 701.26, 608.2b): each target that is still legal as the ability resolves. Argothian
/// Elder, Candelabra of Tawnos and Garruk, Curse Breaker (for lands), Formidable Speaker, Kiora, Behemoth Beckoner, Voltaic Key, Manifold Key, Earthcraft, Hapatra, the Desert Frost and Deceiver Exarch and Divining Duelist (as a mode) print it.
pub fn untap_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = crate::targets::legal_objects(g, item);
    g.untap_together(&permanents);
    Ok(())
}

/// "Tap target creature. It doesn't untap during its controller's untap step for as long as you control [this creature]."
/// (CR 502.3, 611.2b): it ends the first time this creature is gone or another player controls it, and never comes back (the
/// rulings); if it has already left or changed hands as this resolves, the target is still tapped but untaps normally. With no
/// target chosen ("up to one") it does nothing. Ty Lee, Chi Blocker, Tidebinder Mage and Dungeon Geists print it.
pub fn tap_target_while_you_control_source(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        tap_while_you_control_source(g, item, creature);
    }
    Ok(())
}

/// "Tap [`creature`]. It doesn't untap during its controller's untap step for as long as you control [this creature]" (CR 502.3,
/// 611.2b), as `tap_target_while_you_control_source` does it to its target. Wall of Stolen Identity does it to the creature it copied.
pub fn tap_while_you_control_source(g: &mut dyn Game, item: &StackItem, creature: ObjectId) {
    g.tap(creature);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::WhileSourceControlled);
}

/// "You may tap target creature" (CR 608.2d, 608.2b): the target is read as the ability resolves, and only if it is still legal
/// is its controller asked whether to tap it (a plain "you may"). Nothing is asked when no target was chosen or it is gone.
/// Niblis of the Mist, Somnomancer and Leonin Snarecaster print it.
pub fn may_tap_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if ask_may_this_card(g, item, Purpose::Optional)? {
        g.tap(creature);
    }
    Ok(())
}

/// "Sacrifice it. When you do, ..." (CR 701.21a, 603.12): this permanent is sacrificed, and the card's `delayed` ability number 0
/// triggers as a reflexive ability only if it really was (it had already gone, or could not be sacrificed: nothing). Claim the
/// Kingdom, Death to Our Enemies, Doom Reigns Supreme, Rewrite History and Villainous Syndication print it after "When the fourth
/// plan counter is put on this".
pub fn sacrifice_this_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.sacrifice(item.controller, &[item.object]).is_empty() {
        return Ok(());
    }
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// "You may tap [target creature]" (CR 603.5, 701.26a): the "may" is asked of the ability's controller as it resolves, and a yes taps
/// the targets still legal (CR 608.2b) together. Nothing is asked when none of those is untapped, since only an untapped permanent can
/// be tapped. Flanking Troops, Niblis of the Urn, Seasoned Marshal, Alaborn Cavalier and Gustcloak Cavalier print it with one target
/// creature, Cho-Arrim Bruiser with up to two.
pub fn you_may_tap_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let untapped: Vec<ObjectId> = crate::targets::legal_objects(g, item).into_iter().filter(|&id| !g.obj(id).tapped).collect();
    if !untapped.is_empty() && ask_may(g, item.controller, item.object, Purpose::Tap)? {
        g.tap_together(&untapped);
    }
    Ok(())
}

/// "This creature doesn't untap during its controller's next untap step" (CR 502.3, 611.2a): the source itself stays tapped through
/// the next untap step of whoever controls it when that step comes, not of the player who controls it as this resolves. Nothing
/// happens if the source has left the battlefield (CR 400.7). Lead Golem and Apes of Rath print it as an attack trigger.
pub fn this_doesnt_untap_during_its_controllers_next_untap_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object) {
        g.add_effect(item.object, item.object, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

/// "If [...], it doesn't untap during your next untap step" (CR 502.3, 611.2a): the source stays tapped through the next untap step of the
/// player who controls the ability, and of no one else: under another player's control it untaps in that player's
/// (`Duration::DuringNextUntapStepOf`). Nothing happens if the source has left the battlefield (CR 400.7). Spectral Bears and Spectral
/// Force print it as an attack trigger.
pub fn this_doesnt_untap_during_your_next_untap_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object) {
        g.add_effect(item.object, item.object, EffectKind::DoesntUntap, Duration::DuringNextUntapStepOf(item.controller));
    }
    Ok(())
}

/// "Target creature gets +`P`/+`T` until end of turn. Untap that creature." (CR 608.2c, 611.2a, 701.26b): the target is chosen as
/// the ability goes on the stack; one instruction holds the pump and the sentence after it is the untap. Nothing happens if the
/// target is no longer legal (CR 608.2b). Seedcradle Witch (+3/+3), Refuse to Yield (+2/+7) and Savage Surge (+2/+2) print it, and of
/// "another target attacking creature" Restless Ridgeline (+2/+0) and Bazaar Krovod (+0/+2).
pub fn target_creature_gets_and_untaps<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| g.add_effect(item.object, creature, EffectKind::Pump(P, T), Duration::EndOfTurn));
    g.end_sentence();
    g.untap(creature);
    Ok(())
}

/// "Untap target creature. It gets +`P`/+`T` until end of turn." (CR 608.2c, 611.2a, 701.26b): the target is chosen as the spell goes on
/// the stack; the untap is one sentence and the pump the next. Nothing happens if the target is no longer legal (CR 608.2b).
/// Gerrard's Command (+3/+3), Gift of Growth (+2/+2, kicked +4/+4), Inspirit (+2/+4) and Ornamental Courage (+1/+3) print it, and
/// Alarum (+1/+3) of a nonattacking creature.
pub fn untap_target_creature_and_it_gets<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.untap(creature);
    g.end_sentence();
    crate::pump(g, item.object, creature, P, T);
    Ok(())
}

/// "That creature doesn't untap during its controller's next untap step" (CR 502.3, 611.2a): the creature the trigger is about
/// (`StackItem::subject`) stays tapped through the next untap step of whoever controls it then; nothing if it has left the battlefield
/// (CR 400.7). Cleric of Chill Depths, Wall of Frost, Labyrinth Minotaur and Vertigo Spawn print it of a creature they block.
pub fn that_creature_doesnt_untap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = item.subject.object()
        && is_live(g, creature)
    {
        g.add_effect(item.object, creature, EffectKind::DoesntUntap, Duration::DuringItsControllersNextUntapStep);
    }
    Ok(())
}

/// "You may untap [it / that creature] and remove it from combat" (CR 506.4, 603.5, 701.26b): the creature the trigger is about
/// (`StackItem::subject`), or the ability's source when the trigger names no other. One question for both, asked as the ability resolves
/// and only while the creature is tapped or attacking, so that a yes does something. Gustcloak Harrier, Runner, Sentinel and Skirmisher
/// print it about themselves, Gustcloak Savior about any creature you control that becomes blocked.
pub fn you_may_untap_it_and_remove_it_from_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creature = item.subject.object().unwrap_or(item.object);
    if !is_live(g, creature) || !(g.obj(creature).tapped || g.is_attacking(creature)) {
        return Ok(());
    }
    if ask_may(g, item.controller, item.object, Purpose::Optional)? {
        g.untap(creature);
        g.remove_from_combat(creature);
    }
    Ok(())
}

/// "Sacrifice another creature. If you can't, this deals `N` damage to you" (CR 701.21a, 608.2c, 120.3): the sacrifice is no
/// "may", so a player with another creature they can sacrifice chooses one, and only a player with none is dealt the damage, by
/// the ability's source. Lord of the Pit (7) and the Demon token of Rite of Belzenlok (6) print it of their controller's upkeep.
pub fn sacrifice_another_creature_or_be_dealt<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = crate::select::another_creature_permanents(crate::select::as_many_as_can(1));
    let sacrificed = may_sacrifice(g, item.controller, item.object, rule)?;
    g.end_sentence();
    if sacrificed.is_empty() {
        g.damage(item.object, Target::Player(item.controller), N);
    }
    Ok(())
}

/// "You may sacrifice a creature. When you do, ..." (CR 701.21a, 603.12): `may_sacrifice_when_you_do` with any creature, which
/// may be the source itself. Grist, the Hunger Tide (-2) and Unscrupulous Contractor print it, as do Cabal Therapist, Fireblade
/// Artist, Kardur's Vicious Return and Shrapnel Slinger.
pub fn may_sacrifice_a_creature_when_you_do(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_sacrifice_when_you_do(g, item, crate::select::creature_cards(crate::select::up_to(1)))
}

/// "You may sacrifice a [quality]. When you do, ..." (CR 701.21a, 603.12): the permanent `rule` allows is chosen as the ability
/// resolves, not targeted; the card's `delayed` ability number 0 triggers as a reflexive ability, its targets chosen as it goes
/// on the stack, only if one was sacrificed, whether or not the source is still on the battlefield. Boilerbilges Ripper, Dahar
/// Master, Gastal Blockbuster, General Traag, Killmonger, Lithobraking, Selfcraft Mechan, The Fugitive Doctor and Winter, Tormented Loner (migrated)
/// and Glorifier of Suffering print it.
pub fn may_sacrifice_when_you_do(g: &mut dyn Game, item: &StackItem, rule: Selection) -> Result<(), Suspend> {
    if may_sacrifice(g, item.controller, item.object, rule)?.is_empty() {
        return Ok(());
    }
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// "You may sacrifice another creature. When you do, [an effect sized by that creature's power]" (CR 701.21a, 603.12): the creature
/// is chosen as the ability resolves, not targeted, and nothing is asked with no other creature. The card's `delayed` ability number
/// 0 triggers as a reflexive ability only if one was sacrificed, and its X is the power that creature last had on the battlefield
/// (CR 608.2h), its pumps and counters included; a power below 0 is 0 (CR 107.1b). Bolg of the North and Heart-Piercer Manticore
/// print it.
pub fn may_sacrifice_another_creature_when_you_do_with_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = crate::select::another_creature_permanents(crate::select::up_to(1));
    let Some(&card) = may_sacrifice(g, item.controller, item.object, rule)?.objects().first() else { return Ok(()) };
    let power = crate::history::power_of_sacrificed_permanent(g, card).max(0) as u32;
    g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None, power);
    Ok(())
}

/// "The owner of [a permanent] puts it into their library second from the top or on the bottom" (CR 401.4, 400.3): its owner,
/// not the ability's controller, chooses which, and it moves as it stands on the battlefield. The card lists the two options
/// in its `labels`, "Second from the top" first and "On the bottom" second. Wan Shi Tong, All-Knowing and Trickster's
/// Stratagem print it.
pub fn owner_puts_into_library_second_from_top_or_on_the_bottom(g: &mut dyn Game, item: &StackItem, permanent: ObjectId) -> Result<(), Suspend> {
    let owner = g.obj(permanent).owner;
    let card = item.ability.card;
    let second_from_top = crate::choose::one_of(g, owner, item.object, vec![Label::Card(card, 0), Label::Card(card, 1)])? == 0;
    g.put_into_library(&[permanent], if second_from_top { LibraryPlace::FromTop(1) } else { LibraryPlace::Bottom });
    Ok(())
}

/// "You may [do something]" (CR 117.3, 609.3): asks `player` whether to, for `purpose`, and says whether they did. The
/// question is the usual `May`, so a scenario answers it with `Accept` or `Decline`. Ad Nauseam, Cori-Steel Cutter and Currency Converter ask
/// it.
pub fn ask_may(g: &mut dyn Game, player: PlayerId, source: ObjectId, purpose: Purpose) -> Result<bool, Suspend> {
    Ok(g.ask(player, RequestKind::May { source, purpose })? == Answer::Yes)
}

/// "You may pay any amount of {E}" (CR 107.14, 608.2d): the resolving item's controller chooses how many of their energy counters to
/// pay, from none to all they have then, and pays that many at once. How many were paid; none is not paying. Galvanic Discharge,
/// Die Young, Aether Spike, Wheel of Potential and Suppression Ray print it, and as "one or more {E}" Territorial Aetherkite, Rampaging
/// Aetherhood, Localized Destruction, Aether Refinery and Pia Nalaar, Chief Mechanic.
pub fn pay_any_energy(g: &mut dyn Game, item: &StackItem) -> Result<u32, Suspend> {
    let you = item.controller;
    let most = g.state().player(you).energy();
    let paid = crate::choose::number(g, you, item.object, 0, most, "Pay energy")?;
    g.pay_energy(you, paid);
    Ok(paid)
}

/// "You get {E}{E}{E} (three energy counters), then you may pay any amount of {E}. [This spell] deals that much damage to that
/// [target]" (CR 107.14, 608.2d, 120.3): the first target. Galvanic Discharge and Harnessed Lightning print it.
pub fn get_three_energy_then_pay_any_for_damage_to_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    you_get_energy::<3>(g, item)?;
    let paid = pay_any_energy(g, item)?;
    crate::damage_target(g, item, 0, paid);
    Ok(())
}

const MAY_GET_MINUS_ONE: Question =
    Question::new("GetMinusOneMinusOne", "have the targeted creature get -1/-1 until end of turn?", "Chosen as the ability resolves", "Get -1/-1", "Don't");
const MAY_GET_MINUS_TWO: Question =
    Question::new("GetMinusTwoMinusTwo", "have the targeted creature get -2/-2 until end of turn?", "Chosen as the ability resolves", "Get -2/-2", "Don't");

/// "You may have target creature get -`N`/-`N` until end of turn" (CR 603.5, 608.2b, 611.2a): the target is not optional and is
/// chosen as the ability goes on the stack; the "may" is asked as it resolves. An ability whose target is no longer legal does not
/// resolve, so nothing is asked. Dreamspoiler Witches and Fourth Bridge Prowler print it of one, Blightcaster and Undead
/// Executioner of two.
pub fn may_have_target_creature_get_minus<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let question = const {
        match N {
            1 => &MAY_GET_MINUS_ONE,
            2 => &MAY_GET_MINUS_TWO,
            _ => panic!("no question is worded for this number"),
        }
    };
    if ask_may(g, item.controller, item.object, Purpose::Ask(question))?
        && let Some(creature) = crate::targets::object(g, item, 0)
    {
        crate::pump(g, item.object, creature, -N, -N);
    }
    Ok(())
}

/// "Each player sacrifices a nontoken creature of their choice" (CR 701.21a, 101.4, 111.1): every player, the controller included,
/// chooses in turn order among the creatures they control that are not tokens, and the creatures chosen are sacrificed together.
/// A creature that is the ability's own source is one of them. Accursed Marauder, Chain Devil and Gaius van Baelsar print it.
pub fn each_player_sacrifices_a_nontoken_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::each_player_sacrifices(g, item.object, 1, |q, id| q.chars(id).is(CardType::Creature) && !q.obj(id).token)?;
    Ok(())
}

/// "Each opponent sacrifices `N` creature[s] of their choice" (CR 701.21a, 101.4): as `each_player_sacrifices_creatures`, for the
/// opponents of the ability's controller alone (`each_opponent_sacrifices`). Dictate of Erebos, Tithing Blade, Chittering Harvester
/// and Goremand print it of one.
pub fn each_opponent_sacrifices_creatures<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::each_opponent_sacrifices(g, item.controller, item.object, u32::from(N), |q, id| q.chars(id).is(CardType::Creature))
}

/// One player's part of "[player] loses `life` life unless they discard a card" (CR 608.2d, 701.9, 119.3): a player with a card in
/// hand chooses whether to discard one (`question`, a `May` a scenario answers with `Accept` or `Decline`) and then which; nothing
/// is asked of an empty hand, which cannot, nor of a player the spell or ability of `causer` may not cause to discard (CR 101.2: Tamiyo,
/// Collector of Tales), who cannot choose the impossible option (CR 608.2d), so that player loses the life. The choice goes into `chosen`, for the caller to do the discards and the life loss together, one action (CR 101.4; `Game::together`).
/// Ob Nixilis, the Adversary (each opponent) and Painful Quandary (the player who cast the spell) print it.
pub fn choose_to_discard_a_card_or_lose_life(
    g: &mut dyn Game,
    causer: PlayerId,
    player: PlayerId,
    source: ObjectId,
    question: &'static Question,
    life: i32,
    chosen: &mut Vec<Together>,
) -> Result<(), Suspend> {
    if g.state().zone(Zone::hand(player)).is_empty()
        || !may_cause(&*g, causer, player, CauseKind::Discard)
        || !ask_may(g, player, source, Purpose::Ask(question))?
    {
        chosen.push(Together::Life { player, amount: -life });
    } else {
        chosen.extend(crate::choose_from_hand(g, player, source, 1)?.into_iter().map(|card| Together::Discard { card }));
    }
    Ok(())
}

/// "Each player sacrifices `N` land[s] of their choice" (CR 701.21a, 101.4): as `each_player_sacrifices_creatures`, for lands. Akki
/// Blizzard-Herder and Hurloon Shaman print it, on dying, and Ember Swallower as it becomes monstrous. A player with fewer than `N`
/// lands sacrifices them all.
pub fn each_player_sacrifices_lands<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::each_player_sacrifices(g, item.object, u32::from(N), |q, id| q.chars(id).is(CardType::Land))?;
    Ok(())
}

/// "Each player sacrifices `N` creature[s] of their choice" (CR 701.21a, 101.4): every player, the controller included, chooses
/// in turn order from the active player knowing the earlier choices (CR 101.4b: each is told to every player as it is made, the
/// core's `Event::Chose`), and the creatures chosen are sacrificed together; a player
/// with fewer than `N` creatures sacrifices them all. Innocent Blood, Dghor, Bloodletter, Liliana, Dreadhorde General (two) and
/// Blasphemous Edict (thirteen) print it.
pub fn each_player_sacrifices_creatures<const N: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::each_player_sacrifices(g, item.object, u32::from(N), |q, id| q.chars(id).is(CardType::Creature))?;
    Ok(())
}

/// "That player sacrifices a [permanent] of their choice" (CR 701.21a): the player the trigger is about (`StackItem::subject`), whoever
/// controls the ability, sacrifices one permanent they control with at least one of the card types `TYPES` (`card_types`). They
/// choose among several, and nothing is asked with one or none. Mana Vortex (a land), Molder Slug (an artifact),
/// Sheoldred, Whispering One, Kuon's Essence, Demon of Loathing and Cabal Executioner (a creature) and Braids, Cabal Minion (an artifact,
/// creature, or land) print it.
pub fn that_player_sacrifices<const TYPES: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    crate::sacrifice_chosen(g, player, item.object, 1, |chars| chars.types.0 & TYPES != 0).map(drop)
}

const PAY_TO_GAIN_LIFE: Question = Question::new("GainLife", "pay {cost} to gain 1 life?", "", "Pay {cost}", "Don't pay");

/// "You may pay [cost]. If you do, you gain 1 life." (CR 608.2d, 118.12, 119.3) as the ability resolves: its controller is asked
/// whether to pay `cost`, and gains 1 life only if they did. Farmstead, Ivory Cup and Soul Net print it.
pub fn may_pay_to_gain_life(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost, &PAY_TO_GAIN_LIFE)? {
        g.gain_life(item.controller, 1);
    }
    Ok(())
}

const PAY_TO_GAIN_FLYING: Question = Question::new("GainFlying", "pay {cost} for flying until end of turn?", "", "Pay {cost}", "Don't pay").no_default();

/// "You may pay [cost]. If you do, [this creature] gains flying until end of turn." (CR 608.2d, 118.12, 702.9) as the ability
/// resolves: its controller is asked whether to pay `cost`, and the ability's source gains flying only if they did. Skyline Scout,
/// Order of the Golden Cricket and Arrogant Poet (2 life) print it.
pub fn may_pay_to_gain_flying(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost, &PAY_TO_GAIN_FLYING)? {
        this_gains_flying(g, item)?;
    }
    Ok(())
}

const PAY_TO_RETURN_THIS_TO_HAND: Question =
    Question::new("ReturnToHand", "pay {cost} to return {subject} to your hand?", "It is in your graveyard", "Pay {cost}", "Leave it");

/// "You may pay [cost]. If you do, return this card from your graveyard to your hand." (CR 608.2d, 118.12, 400.3) as the
/// ability resolves: its controller is asked whether to pay `cost`, and the card returns only if they did; a card that has left
/// the graveyard by then is a new object and is not returned (CR 400.7). Killian's Confidence, Gabriel Lorca, Mirror Menace,
/// Shambling Cie'th, Furious Forebear and Ghastly Remains print it.
pub fn may_pay_to_return_this_to_hand(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost, &PAY_TO_RETURN_THIS_TO_HAND)? {
        return_this_to_hand(g, item)?;
    }
    Ok(())
}

const PAY_TO_RETURN_FIRST_TARGET_TO_HAND: Question =
    Question::new("ReturnToHand", "pay {cost} to return the target card to your hand?", "", "Pay {cost}", "Leave it");

/// "You may pay [cost]. If you do, return target [card] from your graveyard to your hand." (CR 608.2d, 118.12, 400.3) as the
/// ability resolves: its controller is asked whether to pay `cost`, and the first target returns only if they did and it is
/// still a legal target (CR 608.2b). Veinwitch Coven and Genesis print it.
pub fn may_pay_to_return_first_target_to_hand(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost, &PAY_TO_RETURN_FIRST_TARGET_TO_HAND)? {
        return_first_target_to_hand(g, item)?;
    }
    Ok(())
}

const RETURNED_UNLESS_ITS_CONTROLLER_PAYS: Question =
    Question::new("ReturnedUnlessPaid", "pay {cost}, or {subject} is returned to its owner's hand?", "", "Pay {cost}", "Let it return");

/// "Return target creature to its owner's hand unless its controller pays {1}" (CR 118.12, 608.2c): the target in `SLOT` is
/// returned unless its controller pays {1}, which they may make mana for while asked (CR 118.12a); nothing is
/// asked if that target is no longer a legal one (CR 608.2b). Each `SLOT` of one spell is judged on its own. Crystal Shard
/// and Erratic Portal print it for the first target (`SLOT` 0), and Withdraw for its second (`SLOT` 1).
pub fn return_target_to_hand_unless_its_controller_pays<const SLOT: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, SLOT) else { return Ok(()) };
    let payer = g.controller(permanent);
    if !g.may_pay_worded(g.item_asker(item, payer), permanent, Cost::mana(generic(1)), Wording::fixed(&RETURNED_UNLESS_ITS_CONTROLLER_PAYS))? {
        g.return_to_hand(&[permanent]);
    }
    Ok(())
}

/// "[Player] may cast [card] without paying its mana cost" as the effect resolves (CR 608.2g, 118.9): `player` casts it then
/// or not at all, its timing waived, X 0 (CR 107.3b), its additional costs paid. Nothing is asked when they could not cast
/// it at all (a land, no legal target for them, split second on the stack), unless the card is hidden from another player
/// (`choose::hidden_from_others`: a hideaway land's face-down card), which is asked about whatever it is (CR 400.2, 406.3), a
/// yes casting nothing; asked, they may decline, then choose the face where there is more than one. A cast that can't be made or that they give up is reversed to the moment before it was
/// begun (CR 734.1), so they are asked again among the ways not yet tried, and a no leaves it where it was
/// (`play_during_resolution::may_play`). `player` is the effect's controller or the player it names (`CastTerms::caster`:
/// the card's owner, "that player"). Whether it was cast. Spell Queller (its owner), Ore-Rich Stalactite and the hideaway
/// lands' "play the exiled card" print it.
pub fn may_cast_without_paying(g: &mut dyn Game, player: PlayerId, card: ObjectId) -> Result<bool, Suspend> {
    if !g.could_cast_during_resolution_by(card, player) && !crate::choose::hidden_from_others(g, player, card) {
        return Ok(false);
    }
    let terms = CastTerms { instead: Some(ManaCost::ZERO), caster: Some(player), ..CastTerms::default() };
    crate::play_during_resolution::may_play(g, player, card, terms, false, Purpose::CastFree)
}

/// "You may draw `n` cards" (CR 121.3, 121.2b): not offered when `player` can't draw that many ("can't draw more than one
/// card each turn" forbids a choice of two even before any card is drawn, Narset, Parter of Veils' ruling); asked with
/// `question`, and the cards drawn on a yes. Whether they chose to draw. Leovold, Emissary of Trest, Consecrated Sphinx and
/// Sylvan Library print it.
pub fn may_draw(g: &mut dyn Game, player: PlayerId, source: ObjectId, n: u32, question: &'static Question) -> Result<bool, Suspend> {
    let draws = ask_may_draw(g, player, source, n, question)?;
    if draws {
        g.draw(player, n);
    }
    Ok(draws)
}

/// Whether `player` chooses to draw the `n` cards of `may_draw`, not asked and false when they can't; the draw is the caller's. "You may
/// draw ... Do this only once each turn" asks it, for the choice to be noted before the draw (`Game::note_done`):
/// `may_draw_that_many_once_each_turn` and Corruption of Towashi.
pub fn ask_may_draw(g: &mut dyn Game, player: PlayerId, source: ObjectId, n: u32, question: &'static Question) -> Result<bool, Suspend> {
    Ok(!g.cant_draw(player, n) && ask_may(g, player, source, Purpose::Ask(question))?)
}

/// "[Player] may draw up to `n` cards" (CR 121.2b, 121.3): `player` chooses how many, from none to `n`, as the
/// effect resolves, before any card is drawn (Arcane Denial's ruling). A number they can't draw is not offered ("can't draw
/// more than one card each turn" leaves a choice of one at most, CR 121.2b), and nothing is asked of a player who can't
/// draw at all (CR 121.3). Only the choice: the caller draws, so "each player may draw up to two" asks every player before
/// anyone draws (CR 101.4, 121.2c). Arcane Denial, Truce, Temporary Truce, Indentured Djinn and Shah of Naar Isle print it.
pub fn how_many_to_draw_up_to(g: &mut dyn Game, player: PlayerId, source: ObjectId, n: u32) -> Result<u32, Suspend> {
    let Some(most) = (1..=n).rev().find(|&k| !g.cant_draw(player, k)) else { return Ok(0) };
    crate::choose::number(g, player, source, 0, most, "How many cards to draw")
}

const MAY_DRAW_A_CARD: Question = Question::new("Draw", "draw a card?", "", "Draw", "Don't draw");

const MAY_DRAW_THAT_MANY_ONCE: Question = Question::new("Draw", "draw that many cards?", "One for each +1/+1 counter put  ·  only once each turn", "Draw", "Don't draw");

/// "You may draw that many cards. Do this only once each turn." (CR 603.2h, 121.3): the effect of a triggered ability whose
/// `item.data[0]` is the number of +1/+1 counters just put, so it offers to draw that many. Asked only while its source has
/// not chosen to draw with this ability this turn. Choosing to draw is what is done once (Screeching Scorchbeast's 2024-03-08 ruling: "Once
/// you choose to do so, the ability will no longer trigger for the rest of the turn"), so a yes whose draws a replacement took
/// uses it up too, and a refusal doesn't; not offered to a player who can't draw that many (CR 121.3, 121.2b).
/// Terrasymbiosis (counters put on a creature you control) and Chekov and McCoy (on itself) print it.
pub fn may_draw_that_many_once_each_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.data[0] == 0 || g.history().done_by(item) {
        return Ok(());
    }
    if ask_may_draw(g, item.controller, item.object, item.data[0], &MAY_DRAW_THAT_MANY_ONCE)? {
        g.note_done(item);
        g.draw(item.controller, item.data[0]);
    }
    Ok(())
}

const MAY_DRAW_FOR_THE_DAMAGE: Question = Question::new("Draw", "draw that many cards?", "One for each point of damage", "Draw", "Don't draw");

/// "You may draw that many cards" (CR 121.3, 608.2d) of a trigger on damage, `n` being the damage it was about (above 0, CR 120.8):
/// all of them or none, asked of the ability's controller, not offered a player who can't draw that many (`may_draw`). Starwinder
/// and Cold-Eyed Selkie print it.
pub fn may_draw_that_many(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    may_draw(g, item.controller, item.object, n, &MAY_DRAW_FOR_THE_DAMAGE)?;
    Ok(())
}

/// "You may draw a card" (CR 121.3, 608.2d): asked of the ability's controller, not offered a player who can't draw a card
/// (`may_draw`). Leovold, Emissary of Trest and Mister Fantastic, Reed Richards print it.
pub fn may_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_draw(g, item.controller, item.object, 1, &MAY_DRAW_A_CARD)?;
    Ok(())
}

const PAY_OR_THEY_MAY_DRAW: Question = Question::new("Pay", "pay {cost}, or the ability's controller may draw a card?", "", "Pay {cost}", "Don't pay");

/// "You may draw a card unless that player pays `cost`" (CR 118.12a, 608.2d, 121.3), for a trigger about a player
/// (`StackItem::subject`, "that player"): that player chooses first whether to pay, and only if they don't is the ability's
/// controller asked whether to draw (the rulings: "You don't have to decide whether or not to draw a card until after the
/// player decides whether or not to pay"). Mystic Remora ({4}) and Rhystic Study ({1}) print it.
pub fn may_draw_a_card_unless_that_player_pays(g: &mut dyn Game, item: &StackItem, cost: Cost) -> Result<(), Suspend> {
    let Some(payer) = item.subject.player() else { return Ok(()) };
    if !g.may_pay(g.item_asker(item, payer), item.object, cost, &PAY_OR_THEY_MAY_DRAW)? {
        may_draw_a_card(g, item)?;
    }
    Ok(())
}

const MAY_LOOT: Question = Question::new("Draw", "draw a card?", "If you do, discard a card", "Draw and discard", "Don't draw");

/// "You may draw a card. If you do, discard a card" (CR 118.12, 121.3, 608.2c): the choice is not offered a player who can't
/// draw (`may_draw`), and "if you do" is whether the player chose to, "regardless of what events actually occurred", so a draw
/// that a replacement took (CR 614.6) or an empty library made (CR 121.3) is still followed by the discard. Smuggler's Copter,
/// Jeskai Ascendancy, Duelist of the Mind and The Celestus print it.
pub fn may_draw_then_discard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let player = item.controller;
    if may_draw(g, player, item.object, 1, &MAY_LOOT)? {
        g.end_sentence();
        crate::discard_chosen(g, player, item.object, 1)?;
    }
    Ok(())
}

const MAY_MILL_A_CARD: Question = Question::new("Mill", "mill a card?", "The top card of your library goes into your graveyard", "Mill", "Don't mill");
const MAY_MILL_TWO: Question = Question::new("Mill", "mill two cards?", "The top two cards of your library go into your graveyard", "Mill two", "Don't mill");
const MAY_MILL_THREE: Question = Question::new("Mill", "mill three cards?", "The top three cards of your library go into your graveyard", "Mill three", "Don't mill");
const MAY_MILL_CARDS: Question = Question::new("Mill", "mill cards?", "That many cards from the top of your library go into your graveyard", "Mill", "Don't mill");

/// Whether the ability's controller chooses to mill `n` cards, `question` the `May` they are asked; the mill is the caller's. A
/// player can't choose to mill more cards than their library holds (CR 701.17b, 608.2d), so with fewer than `n` cards in it they
/// are not asked and the answer is no: that says nothing of a hidden zone, as anyone may count a library (CR 401.3). `n` is the
/// number the text says, whatever a replacement effect would make of it (CR 614.1a). `may_mill`, Barrowgoyf ("you may mill that
/// many cards. If you do") and Deep Spawn ("unless you mill two cards") ask it.
pub fn ask_may_mill(g: &mut dyn Game, item: &StackItem, n: usize, question: &'static Question) -> Result<bool, Suspend> {
    if g.state().library_cards(item.controller).count() < n {
        return Ok(false);
    }
    ask_may(g, item.controller, item.object, Purpose::Ask(question))
}

/// "You may mill `n` cards" (CR 701.17a): asked of the ability's controller if their library holds that many (`ask_may_mill`), then
/// the mill. Mole Man's Moloid tokens and Patchwork Beastie (one card), Visage of Dread (two), Rainveil Rejuvenator (three) and
/// Lasyd Prowler (the lands they control) print it.
pub fn may_mill(g: &mut dyn Game, item: &StackItem, n: usize) -> Result<(), Suspend> {
    let question = match n {
        1 => &MAY_MILL_A_CARD,
        2 => &MAY_MILL_TWO,
        3 => &MAY_MILL_THREE,
        _ => &MAY_MILL_CARDS,
    };
    if ask_may_mill(g, item, n, question)? {
        g.mill(item.controller, n as u32);
    }
    Ok(())
}

/// "You may mill a card" (CR 701.17a): `may_mill` of one card, for an ability's whole effect.
pub fn may_mill_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_mill(g, item, 1)
}

/// "You may [do something with] this card" (CR 113.6k): `ask_may` for a card that triggered from a zone it
/// functions in, asked only while the card is still the object that triggered (CR 400.7). Once it has left, nothing is asked
/// and the answer is no. Squee, Goblin Nabob and Vengevine ("you may return this card from your graveyard") and Creeping
/// Chill ("you may exile it") ask it.
pub fn ask_may_this_card(g: &mut dyn Game, item: &StackItem, purpose: Purpose) -> Result<bool, Suspend> {
    if !is_live(g, item.object) {
        return Ok(false);
    }
    ask_may(g, item.controller, item.object, purpose)
}

/// Whether `player` chooses to put onto the battlefield the card an effect has come to, for "you may put it onto the battlefield": the
/// move is the caller's. `entering` is that card - each of the cards a merged permanent became (CR 731.3c) - with the player who would
/// control it. A card that can't enter (`Game::could_enter`) is an impossible option, which can't be
/// chosen (CR 608.2d), so the answer is no and "if you don't" follows. Nothing is asked then, unless the card is hidden from
/// another player (`choose::hidden_from_others`): asked only when it can enter, the question would tell them what it is (CR 400.2).
/// Aid from the Cowl, Matter Reshaper and Narcomoeba ask it.
pub fn ask_may_enter(g: &mut dyn Game, player: PlayerId, source: ObjectId, entering: &[(ObjectId, PlayerId)], purpose: Purpose) -> Result<bool, Suspend> {
    let can = entering.iter().any(|&(card, controller)| g.could_enter(card, controller));
    let hidden = entering.iter().any(|&(card, _)| crate::choose::hidden_from_others(g, player, card));
    Ok((can || hidden) && ask_may(g, player, source, purpose)? && can)
}

const RETURN_TO_BATTLEFIELD: Question = Question::new("ReturnToBattlefield", "return it from your graveyard to the battlefield?", "", "Return it", "Leave it");

/// "You may return this card from your graveyard to the battlefield" (CR 113.6k): `ask_may_enter` of the card that triggered,
/// put onto the battlefield untapped under its controller on a yes. Nothing is asked once it is no longer that object (CR 400.7). Vengevine and Bloodghast print it.
pub fn may_return_this_card_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_enter(g, item.controller, item.object, &[(item.object, item.controller)], Purpose::Ask(&RETURN_TO_BATTLEFIELD))? {
        g.put_onto_battlefield(item.object, item.controller, false)?;
    }
    Ok(())
}

const RETURN_TO_HAND: Question = Question::new("ReturnToHand", "return it from your graveyard to your hand?", "", "Return it", "Leave it");

/// "You may return this card from your graveyard to your hand" (CR 113.6k): `ask_may_this_card` with the question worded for
/// the hand, and the card returned to its owner's hand on a yes. Nothing is asked once it is no longer the object that
/// triggered (CR 400.7). Squee, Goblin Nabob and Fear of Infinity print it.
pub fn may_return_this_card_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_this_card(g, item, Purpose::Ask(&RETURN_TO_HAND))? {
        g.return_to_hand(&[item.object]);
    }
    Ok(())
}

/// "When enchanted permanent is put into a graveyard, you may return this card from your graveyard to your hand" (CR 603.6c,
/// 400.7). The Aura's ability triggers while the Aura is still on the battlefield, so its object is the Aura as it was there.
/// The enchanted permanent goes first; the Aura follows it into the graveyard as a state-based action, and the card returned
/// is the object the Aura became (CR 400.7f), if it is still there and the graveyard is the ability's controller's own: an Aura
/// another player owns went to that player's. The five Genju print it.
pub fn may_return_this_card_from_graveyard_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yours = Zone::graveyard(item.controller);
    let Some(card) = g.found_all_after_move(item.object).into_iter().find(|&card| g.obj(card).zone == yours) else { return Ok(()) };
    if ask_may(g, item.controller, card, Purpose::Ask(&RETURN_TO_HAND))? {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

/// "Return this card from your graveyard to the battlefield" and "Put this card from your hand onto the battlefield" (CR
/// 400.7): the ability's own source, put onto the battlefield untapped under its controller; nothing if it is no longer the
/// object the ability came from (the core skips a card that changed zones). Darklight Phoenix and Cauldron Familiar print
/// the first, Urban Retreat and Talon Gates of Madara the second, and Derevi, Empyrial Tactician puts
/// itself there from the command zone the same way.
pub fn return_this_card_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_onto_battlefield(item.object, item.controller, false)?;
    Ok(())
}

/// "Return this card from your graveyard to the battlefield with a finality counter on it" (CR 400.7, 122.6, 614.1c): the
/// ability's own source, put onto the battlefield untapped under its controller with the counter already on it, so it is
/// exiled instead of dying (CR 122.1h). The new object, for an ability that goes on to do something with it. Winter Soldier,
/// Icy Assassin prints it.
pub fn put_this_card_onto_battlefield_with_finality(g: &mut dyn Game, item: &StackItem) -> Result<ObjectId, Suspend> {
    g.put_onto_battlefield_with_counters(item.object, item.controller, false, &[(CounterKind::Finality, 1)])
}

/// "Return this card from your graveyard to the battlefield with a finality counter on it" and nothing more. Grim Repriser
/// and Proctor of Potential print it.
pub fn return_this_card_with_finality(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    put_this_card_onto_battlefield_with_finality(g, item)?;
    Ok(())
}

/// "Return this card from your graveyard to the battlefield [tapped] with [N] [kind] counters on it" (CR 400.7, 122.6): the
/// ability's own source, put onto the battlefield under its controller, tapped when `TAPPED`, with the counters already on it;
/// nothing if it is no longer the object the ability came from (the core skips a card that changed zones). `KIND` is `CounterKind::X
/// as usize`. Retrofitted Transmogrant (two +1/+1, tapped), Razorlash Transmogrant (one +1/+1) and Relentless X-ATM092 (a finality
/// counter, tapped) print it.
pub fn return_this_card_with_counters<const KIND: usize, const N: i32, const TAPPED: bool>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_onto_battlefield_with_counters(item.object, item.controller, TAPPED, &[(CounterKind::ALL[KIND], N)])?;
    Ok(())
}

/// "Put a creature card from a graveyard onto the battlefield under your control" (CR 608.2d, 400.7): the controller chooses,
/// as the effect resolves and without targeting, one creature card from any player's graveyard, and it comes under their
/// control. Returns the object that entered, none when no graveyard holds a creature card. Breaking // Entering's Entering
/// and Victor, Valgavoth's Seneschal print it.
pub fn put_a_creature_card_from_a_graveyard_onto_the_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<Option<ObjectId>, Suspend> {
    let you = item.controller;
    let cards: Vec<ObjectId> = crate::graveyards::cards_in_graveyards(g.state()).collect();
    let rule = crate::select::creature_cards(crate::select::as_many_as_can(1));
    let Some(&card) = crate::choose::select(g, you, item.object, Purpose::PutOntoBattlefield, cards, rule)?.first() else {
        return Ok(None);
    };
    Ok(Some(g.put_onto_battlefield(card, you, false)?))
}

/// "Return this card from your graveyard to the battlefield tapped" (CR 400.7): `return_this_card_to_battlefield`, entering
/// tapped. Otharri, Suns' Glory and Teacher's Pest print it.
pub fn return_this_card_to_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_onto_battlefield(item.object, item.controller, true)?;
    Ok(())
}

/// "Put this card from your graveyard onto the battlefield transformed" (CR 712.11a, 400.7): the ability's own source, put onto the
/// battlefield under its controller with its back face up; nothing if it is no longer the object the ability came from (the core
/// skips a card that changed zones). Garland, Knight of Cornelia and Startled Awake print it.
pub fn put_this_card_onto_battlefield_transformed(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_onto_battlefield_transformed(item.object, item.controller, false)?;
    Ok(())
}

/// "Return this [permanent or card] to its owner's hand" (CR 400.3): the ability's own source, from the battlefield or a
/// graveyard. Nothing if it is no longer the object it was by the time the ability resolves (CR 400.7). Altar of the Wretched
/// and Puppet Crafting ("from your graveyard") and Bramble Familiar ("this creature") print it.
pub fn return_this_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.return_to_hand(&[item.object]);
    Ok(())
}

/// "Sacrifice this enchantment: Return target creature to its owner's hand." (CR 602.1, 701.21a, 115.1): the sacrifice is the whole
/// cost, so the enchantment has left before any player can respond. Seal of Removal and Angelic Shield print it.
pub const SACRIFICE_THIS_ENCHANTMENT_TO_RETURN_A_CREATURE: AbilityDef =
    ability(SACRIFICE_THIS, return_first_target_to_hand, "Sacrifice this enchantment: Return target creature to its owner's hand.").targets(&[crate::targets::CREATURE]);

const MAY_RETURN_SUBJECT_TO_HAND: Question = Question::new("ReturnToHand", "return it to its owner's hand?", "", "Return it", "Leave it");

/// "You may return it to its owner's hand" (CR 400.3, 608.2d) where "it" is the permanent the trigger is about (`StackItem::subject`):
/// asked as the ability resolves, and only while that permanent is still on the battlefield (CR 400.7). Cunning Evasion and Cloud
/// Cover print it.
pub fn may_return_subject_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(it) = item.subject else { return Ok(()) };
    if g.is_on_battlefield(it) && ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_RETURN_SUBJECT_TO_HAND))? {
        g.return_to_hand(&[it]);
    }
    Ok(())
}

/// "That player returns a [quality] they control to its owner's hand" (CR 608.2d): `return_a_permanent_you_control_to_hand` for the
/// player the trigger is about (`StackItem::subject`), who chooses, not the ability's controller. Sunken Hope prints it of a
/// creature, Mana Breach, Overburden and Confounding Conundrum of a land, and Blizzard Specter of any permanent.
/// A `rule` of `select::as_many_as_can(1)` returns nothing for a player with other permanents but none of that quality.
pub fn that_player_returns_a_permanent_to_hand(g: &mut dyn Game, item: &StackItem, rule: crate::select::Selection) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let permanents = g.permanents_of(player);
    let chosen = crate::choose::select(g, player, item.object, Purpose::ReturnToHand, permanents, rule)?;
    g.return_to_hand(&chosen);
    Ok(())
}

/// "Return a [quality] you control to its owner's hand" (CR 608.2d): nothing is targeted. As the ability resolves its controller
/// chooses one permanent they control that `rule` takes ("creature", "blue creature", "enchantment", any permanent), asked
/// whenever there is one to choose, and nothing happens with none (CR 101.3, `choose::select`). The chosen
/// permanent may be the ability's own source. Trusted Advisor, Skull Collector and Roaring Primadox print it on upkeep; Cache
/// Raiders, Riptide Chimera and Esperzoa print it with "a permanent", "an enchantment" and "an artifact".
pub fn return_a_permanent_you_control_to_hand(g: &mut dyn Game, item: &StackItem, rule: crate::select::Selection) -> Result<(), Suspend> {
    let permanents = g.permanents_of(item.controller);
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::ReturnToHand, permanents, rule)?;
    g.return_to_hand(&chosen);
    Ok(())
}

/// "Return a [color A] or [color B] creature you control to its owner's hand" (CR 608.2d): nothing is targeted. As the ability
/// resolves its controller chooses one creature they control that is either color (`select::of_either_color`), the ability's own
/// source among them when it is one; with none nothing returns. Lava Zombie and Razing Snidd (black or red), Cavern Harpy,
/// Doomsday Specter and Marsh Crocodile (blue or black), Silver Drake and Sawtooth Loon (white or blue), Horned Kavu, Sparkcaster and Shivan Wurm
/// (red or green), Steel Leaf Paladin and Fleetfoot Panther (green or white) print it.
pub fn return_a_creature_of_either_color_you_control<const A: u8, const B: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = crate::select::creature_permanents(crate::select::exactly(1)).with(crate::select::of_either_color::<A, B>()).called("creature");
    return_a_permanent_you_control_to_hand(g, item, rule)
}

/// "Return a creature you control to its owner's hand" (CR 608.2d): nothing is targeted. As the ability resolves its controller
/// chooses one creature they control, the ability's own source among them (it may return itself), and nothing returns with none.
/// Shrieking Drake, Whitemane Lion, Storm Sculptor, Keymaster Rogue and Stonecloaker print it as they enter, Roaring Primadox and
/// Species Gorger on upkeep.
pub fn return_a_creature_you_control_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    return_a_permanent_you_control_to_hand(g, item, crate::select::creature_permanents(crate::select::exactly(1)))
}

/// "Return a permanent you control to its owner's hand" (CR 608.2d): as `return_a_creature_you_control_to_hand`, with any permanent
/// they control to choose from. Dream Stalker, Emancipation Angel and Kor Skyfisher print it as they enter, Cache Raiders on upkeep.
pub fn return_any_permanent_you_control_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = crate::select::Selection::new(crate::select::exactly(1)).called("permanent");
    return_a_permanent_you_control_to_hand(g, item, rule)
}

/// "Return each creature your opponents control with toughness X or less to its owner's hand, where X is the number of Islands you
/// control" (CR 608.2h, 612.2): X is counted as this resolves, "Islands" as the source's text has the word, and the creatures return
/// together. Spectral Deluge and Scourge of Fleets print it.
pub fn return_opponents_creatures_with_toughness_up_to_your_islands(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let island = crate::lands::word(g, item.object, crate::lands::sub(Subtype::Island));
    let x = crate::permanents_with_subtype_you_control(g, you, island) as i32;
    let creatures: Vec<ObjectId> = g
        .state()
        .opponents(you)
        .flat_map(|opponent| g.permanents_of(opponent))
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).toughness.is_some_and(|toughness| toughness <= x))
        .collect();
    g.return_to_hand(&creatures);
    Ok(())
}

/// "Put this card from your graveyard into your library [second, third] from the top" (CR 401.7): the ability's own source, with
/// `ABOVE` cards left on top of it, or on the bottom of a library with fewer. Nothing if it is no longer the object it was by
/// the time the ability resolves (CR 400.7). Screaming Swarm (second from the top, one above), Bookwurm (third, two) and
/// Borborygmos and Fblthp (from the battlefield, third) print it.
pub fn put_this_into_library_below<const ABOVE: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_into_library(&[item.object], LibraryPlace::FromTop(ABOVE));
    Ok(())
}

/// "Put this [creature or card] on top of its owner's library" (CR 400.3, 401.4): the ability's own source, from the battlefield or
/// a graveyard. Nothing if it is no longer the object it was by the time the ability resolves (CR 400.7). Thalakos Mistfolk ("this
/// creature") and Champion of Stray Souls ("this card from your graveyard") print it.
pub fn put_this_on_top_of_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_into_library(&[item.object], LibraryPlace::Top);
    Ok(())
}

const MAY_RETURN_THIS_TO_HAND: Question = Question::new("ReturnThis", "return {source} to its owner's hand?", "", "Return", "Keep");

/// "You may return this [permanent] to its owner's hand" (CR 400.3, 603.5) as the ability resolves: asked only while it is still
/// the object that triggered (CR 400.7), returned on a yes. Tell Me What You See and Intimidation Campaign print it.
pub fn may_return_this_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may_this_card(g, item, Purpose::Ask(&MAY_RETURN_THIS_TO_HAND))? {
        return_this_to_hand(g, item)?;
    }
    Ok(())
}

/// "Shuffle it into its owner's library" of the ability's own source: the card goes there if it is still where it was put (CR
/// 400.7), and the library is shuffled either way (CR 701.24c). Serra Avatar and Worldspine Wurm print it.
pub fn shuffle_this_into_its_owners_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.put_into_library(&[item.object], LibraryPlace::ShuffledIn);
    Ok(())
}

/// "Return it [that card] to its owner's hand" (CR 400.3) for a dies or put-into-graveyard ability: the card the permanent
/// became, if it is still where it went (CR 400.7e), every card of a merged permanent together (CR 731.3c). The permanent is
/// the one the trigger is about, as it was on the battlefield (its subject: Ares, God of War), or the ability's own source for
/// a trigger about nothing (`triggers::THIS_DIES`: Rancor).
pub fn return_what_it_became_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.found_all_after_move(item.subject.object().unwrap_or(item.object));
    g.return_to_hand(&cards);
    Ok(())
}

/// "Return [target spell] to its owner's hand" (CR 400.3): it leaves the stack without being countered, so one that can't be
/// countered goes too, and a copy ceases to exist (CR 707.10a). With no target, or with it no longer legal, nothing is returned
/// (CR 608.2b). Hullbreaker Horror, Obscura Interceptor and Take It Back print it.
pub fn return_target_spell_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.remove_spell(spell, CounterTo::Hand);
    Ok(())
}

/// "Return target spell or permanent to its owner's hand": a spell leaves the stack for its owner's hand without being
/// countered (CR 400.3, so one that can't be countered goes too); a permanent is returned (CR 400.7: a token ceases to
/// exist, CR 111.7). Which it is is read from the stack. Jeskai Revelation and Sink into Stupor print it.
pub fn return_spell_or_permanent_to_hand(g: &mut dyn Game, object: ObjectId) {
    if g.state().stack.iter().any(|i| i.kind == StackKind::Spell && i.object == object) {
        g.remove_spell(object, CounterTo::Hand);
    } else {
        g.return_to_hand(&[object]);
    }
}

/// "Return target spell or [permanent] to its owner's hand" (CR 400.3, 608.2b): `return_spell_or_permanent_to_hand` of the first target;
/// nothing if it is no longer legal as this resolves. Venser, Shaper Savant ("spell or permanent"), Fatehold Charm ("spell or creature")
/// and Sink into Stupor ("spell or nonland permanent an opponent controls") print it.
pub fn return_first_target_spell_or_permanent_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(object) = crate::targets::object(g, item, 0) {
        return_spell_or_permanent_to_hand(g, object);
    }
    Ok(())
}

/// "Any player may [do something]. If a player does, [something happens]" (CR 101.4, 608.2c-d) as the ability resolves: each player, in
/// turn order from the active player, is asked by `offer`, which says whether they did it. `then` happens as soon as one does,
/// so the players after them choose knowing it, and they are asked all the same (the 2007-02-01 rulings on Argothian Wurm and Brain
/// Gorgers). `then` runs again for each later player who does, and finds nothing left to do. Brain Gorgers (a creature, or it is
/// countered), Prowling Pangolin (two creatures, or it is sacrificed) and Argothian Wurm (a land) print it.
pub fn any_player_may(
    g: &mut dyn Game,
    item: &StackItem,
    mut offer: impl FnMut(&mut dyn Game, PlayerId) -> Result<bool, Suspend>,
    then: fn(&mut dyn Game, &StackItem) -> Result<(), Suspend>,
) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for player in players {
        if crate::players::reached(g, player) && offer(g, player)? {
            then(g, item)?;
        }
    }
    Ok(())
}

/// "Any player may pay [a cost]", and "unless any player pays [a cost]", as the ability resolves (CR 101.4, 118.12a): each player, in
/// turn order from the active player, may pay `payment`, told what the players before them did. Every one of them is asked though one has
/// paid already, as the rulings of Rhystic Cave and Argothian Wurm say of the same words. Whether anyone paid. Icy Prison, Rhystic
/// Circle and Rhystic Scrying print it.
pub fn any_player_pays(g: &mut dyn Game, item: &StackItem, payment: Cost, question: &'static Question) -> Result<bool, Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut paid = false;
    for player in players {
        paid |= crate::players::reached(g, player) && g.may_pay(g.item_asker(item, player), item.object, payment, question)?;
    }
    Ok(paid)
}

/// "Any player may have [this] deal `N` damage to them" (CR 101.4, 608.2c-d, 120.3): `any_player_may`, the resolving object dealing
/// `N` damage to each player who says yes, as soon as they do. Whether any did, for "if no one does": what counts is the choice, not
/// whether the damage was dealt. `question` is the card's own wording. Browbeat (five) and Book Burning (six) print it.
pub fn any_player_may_take_damage<const N: u32>(g: &mut dyn Game, item: &StackItem, question: &'static Question) -> Result<bool, Suspend> {
    let mut anyone = false;
    let take = |g: &mut dyn Game, player: PlayerId| {
        let takes = ask_may(g, player, item.object, Purpose::Ask(question))?;
        if takes {
            g.damage_together(&[(item.object, Target::Player(player), N)]);
            anyone = true;
        }
        Ok(takes)
    };
    any_player_may(g, item, take, |_, _| Ok(()))?;
    Ok(anyone)
}

/// "Any player may sacrifice a land of their choice. If a player does, put this creature on top of its owner's library" (CR 701.21a,
/// 608.2d, 400.3): `any_player_may`, the ability's own source going to its owner's library if it is still the object the ability came
/// from (CR 400.7). Argothian Wurm and Shivan Wumpus print it.
pub fn any_player_may_sacrifice_a_land_to_put_this_on_top_of_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    any_player_may(
        g,
        item,
        |g, player| Ok(!may_sacrifice(g, player, item.object, crate::select::land_cards(crate::select::up_to(1)))?.is_empty()),
        put_this_into_library_below::<0>,
    )
}

/// "You may return up to `N` target [objects] to their owners' hands" (CR 603.5, 608.2b): asked once as the ability resolves, and only if
/// a target is still legal; on a yes those return together. `question` is the card's wording. Tilling Treefolk (land cards in your
/// graveyard) and Hoverguard Sweepers (creatures) print it.
pub fn may_return_each_target_to_hand(g: &mut dyn Game, item: &StackItem, question: &'static Question) -> Result<(), Suspend> {
    let targets = crate::targets::legal_objects(g, item);
    if !targets.is_empty() && ask_may(g, item.controller, item.object, Purpose::Ask(question))? {
        g.return_to_hand(&targets);
    }
    Ok(())
}

const MAY_RETURN_TARGET_TO_HAND: Question = Question::new("ReturnToHand", "return the target to its owner's hand?", "", "Return it", "Leave it");

/// "You may return target [card or permanent] to your hand / its owner's hand" (CR 608.2b, 117.3): asked as the ability resolves, and only
/// if the first target is still legal. Eternal Witness, Graveshifter and Harbinger of the Tides print it.
pub fn may_return_first_target_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_RETURN_TARGET_TO_HAND))? {
        g.return_to_hand(&[card]);
    }
    Ok(())
}

/// The question of a "you may put target ... card from your graveyard on top of your library", for a card that does more once it
/// is answered (Lagonna-Band Storyteller); `may_put_first_target_on_top_of_library` asks it for the others.
pub const MAY_PUT_TARGET_ON_TOP: Question =
    Question::new("MayPutTargetOnTop", "put the target card on top of your library?", "", "Put it on top", "Leave it");

/// "You may put target ... card from your graveyard on top of your library" (CR 401.4, 608.2d): asked on resolution; the first
/// target goes to the top of its owner's library only if it is still a legal target and the answer is yes. Mystic Sanctuary,
/// Mortuary Mire, Dukhara Scavenger and Bloodwater Entity print it.
pub fn may_put_first_target_on_top_of_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_PUT_TARGET_ON_TOP))? {
        g.put_into_library(&[card], LibraryPlace::Top);
    }
    Ok(())
}

const HAVE_TARGET_DISCARD: Question = Question::new("HaveTargetDiscard", "have the target player discard a card?", "", "Discard", "Don't").no_default();

/// "You may have target [player or opponent] discard a card" (CR 603.5, 701.9b): the target is chosen as the ability goes on the
/// stack, and as it resolves its controller decides whether that player discards, even if their hand is empty; the player chooses
/// the card. Nothing is asked when the target is no longer legal (CR 608.2b). Hollowsage and Hag Hedge-Mage (target player), Ebon
/// Dragon and Brutal Nightstalker (target opponent) print it.
pub fn may_have_first_target_player_discard_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&HAVE_TARGET_DISCARD))? {
        crate::discard_chosen(g, player, item.object, 1)?;
    }
    Ok(())
}

/// "Return target [permanent] to its owner's hand" (CR 400.3): the ability's or
/// spell's first target, nothing at all if it is no longer a legal target (CR 608.2b). A token that is returned ceases to
/// exist (CR 111.7). Aether Spellbomb, Banishing Knack, Karakas, Mystic Confluence, Brazen Borrower's Petty Theft and
/// Bounce Off print it, and, for a card in a graveyard, Bala Ged Recovery, Emeritus of Abundance, Auriok
/// Salvagers and Storrev, Devkarin Lich.
pub fn return_first_target_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = crate::targets::object(g, item, 0) {
        g.return_to_hand(&[permanent]);
    }
    Ok(())
}

/// "Return target creature card from your graveyard to your hand. [This source] deals damage equal to that card's power to
/// [the second target]" (CR 608.2b, 208.1, 120.3). The power is the card's as it sits in the graveyard, read before it moves
/// (the rulings of both). A card that is no longer a legal target is not returned and gives no information, so no damage is
/// dealt; a damage target that is gone still lets the card return. A card sent elsewhere instead (a commander, CR 903.9b)
/// still gives its power, as `moved_this_way` says of a "returned this way" that names no zone. A power of 0 or
/// less is no damage (CR 120.8). Lie in Wait (target creature) and Morgue Burst ("the card returned this way", any target)
/// print it.
pub fn return_first_target_to_hand_then_its_power_damages_second_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let power = g.chars(card).power.unwrap_or(0).max(0) as u32;
    g.return_to_hand(&[card]);
    crate::damage_target(g, item, 1, power);
    Ok(())
}

/// "Return target permanent to its owner's hand. Then that player discards a card" (CR 701.9a, 608.2c): the owner of the permanent, as
/// it was when the spell resolved, chooses and discards a card once the permanent is in their hand. Nothing happens if the target is
/// no longer a legal one (CR 608.2b). Recoil and Dinrova Horror print it.
pub fn return_first_target_to_hand_then_its_owner_discards_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let owner = g.obj(permanent).owner;
    g.return_to_hand(&[permanent]);
    crate::discard_chosen(g, owner, item.object, 1)?;
    Ok(())
}

/// "Return [up to one] target [permanent] to its owner's hand. If you controlled it, ..." (CR 400.3, 608.2h): returns the first
/// target and says whether the ability's controller controlled it, read as the effect resolves and before it leaves (CR 608.2h).
/// False when there was no target or it is no longer a legal one (CR 608.2b). Boomerang Basics and Hotshot Investigators print it.
pub fn return_first_target_to_hand_was_yours(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(false) };
    let yours = g.controller(permanent) == item.controller;
    g.return_to_hand(&[permanent]);
    Ok(yours)
}

const MAY_RETURN_TARGET_TO_BATTLEFIELD: Question = Question::new("ReturnToBattlefield", "return the targeted card to the battlefield?", "", "Return it", "Leave it");

/// "You may return target [permanent] card from your graveyard to the battlefield" (CR 608.2b, 117.3, 110.2a): the target is
/// mandatory, chosen as the ability goes on the stack; the "may" is asked as it resolves, and only if the target is still
/// legal. The card enters untapped under the ability's controller. Sun Titan and Bishop of Rebirth print it; Eternal
/// Witness's `may_return_first_target_to_hand` is its sibling.
pub fn may_return_first_target_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if ask_may_enter(g, item.controller, item.object, &[(card, item.controller)], Purpose::Ask(&MAY_RETURN_TARGET_TO_BATTLEFIELD))? {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

/// "Return up to one target [permanent] to its owner's hand", then a +1/+1 counter on this creature (CR 400.3, 122.1) "if you do"
/// (Mirkwood Nurturer) or "if a permanent was returned this way" (Nurturing Pixie). No target, or one that became illegal (CR
/// 608.2b), and nothing is returned. One that is gives the counter wherever it ended up: "if you do" asks only whether the return
/// was begun (CR 118.12), and "returned this way" names no zone (the Flood of Tears ruling, 2019-07-12; `moved_this_way`), so a
/// commander put into the command zone instead (CR 903.9b) counts for both.
pub fn return_first_target_to_hand_then_plus_one_counter_on_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.return_to_hand(&[permanent]);
    g.add_counters(item.object, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Exile target card from a graveyard. Draw a card." (CR 406.2, 121.1) as a spell's, mode's or ability's whole effect. The draw does
/// not ask whether the card was exiled: with its only target illegal the object does not resolve at all (CR 608.2b), so nothing is
/// drawn then. Consecrate, Glorious Decay, Phyrexian Furnace and Test of Loyalty print it.
pub fn exile_first_target_then_draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_first_target(g, item)?;
    g.end_sentence();
    draw(g, item, 1)
}

/// "Exile [up to one] target [object]" (CR 701.13a, 608.2b): Sela, Tal Shiar Paradox, Exorcise, Devourer of Destiny and Soul-Guide
/// Lantern.
pub fn exile_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::exile_target(g, item, 0);
    Ok(())
}

const MAY_EXILE_TARGET: Question = Question::new("Exile", "exile the target?", "", "Exile it", "Leave it");

/// "You may exile target [object]" (CR 701.13a, 608.2b, 608.2d): the target is chosen as the ability goes on the stack, whatever its
/// controller means to do, and whether to exile it as the ability resolves, if it is still legal. It stays exiled whatever happens
/// to the source, and nothing refers to it. Blood Operative, Zombie Cannibal and Grixis Sojourners print it of a card in a
/// graveyard, Lightwielder Paladin of a permanent.
pub fn may_exile_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(it) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_EXILE_TARGET))? {
        g.exile(it);
    }
    Ok(())
}

/// "Exile [up to N] target [objects]" (CR 701.13a, 608.2b): the targets still legal as it resolves are exiled together, and one
/// that became illegal is left alone. Chancellor Gorkon, Dust to Dust and Ulamog, the Ceaseless Hunger print it of permanents,
/// Arashin Sunshield and Skullsnatcher of cards in a graveyard.
pub fn exile_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile_all(&crate::targets::legal_objects(g, item));
    Ok(())
}

/// "Exile target [object]. Scry N" (CR 701.13a, 701.22, 608.2c): the exile, then the scry in the same effect. A spell whose only target is
/// illegal on resolution does neither (CR 608.2b). Devout Decree and Ray of Ruin print it.
pub fn exile_first_target_then_scry<const N: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::exile_target(g, item, 0);
    scry(g, item, N)
}

/// "Exile target [object]", remembered as exiled with the ability's source (CR 607.2a), so that its linked ability
/// ("return the exiled card") finds it; nothing if the target is no longer legal (CR 608.2b). The card stays in exile
/// whatever happens to the source: it is not "until [this] leaves the battlefield" (CR 610.3). Oblivion Ring, Parallax
/// Wave and Skyclave Apparition print it, and Intrepid Paleontologist, which exiles a card from a graveyard.
pub fn exile_first_target_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(permanent) = crate::targets::object(g, item, 0) {
        g.exile_with(&[permanent], g.linked(item), false);
    }
    Ok(())
}

/// "Exile target spell", remembered as exiled with the ability's source (CR 607.2a): the spell leaves the stack without being
/// countered (CR 701.6a), so one that can't be countered is exiled too (its ruling), and an exiled copy of a spell ceases to exist
/// (CR 707.10a). Nothing happens if the target is no longer legal (CR 608.2b). Spell Queller and Ashiok's Erasure print it.
pub fn exile_first_target_spell_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(spell) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.remove_spell(spell, CounterTo::Exile);
    if let Some(exiled) = g.obj(spell).became {
        g.link_exiled(&[exiled], g.linked(item));
    }
    Ok(())
}

/// "You may exile target [object]", remembered as exiled with the ability's source (CR 607.2a, 608.2d): the target is chosen as the
/// ability goes on the stack, whatever its controller means to do, and whether it is exiled is chosen as it resolves. A target
/// no longer legal is not asked about (CR 608.2b). The imprint abilities of Extraplanar Lens, Mirror Golem, Mourner's Shield and
/// Phyrexian Ingester print it.
pub fn may_exile_first_target_with_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if crate::targets::object(g, item, 0).is_some() && ask_may(g, item.controller, item.object, Purpose::Optional)? {
        exile_first_target_with_this(g, item)?;
    }
    Ok(())
}

/// "Defending player loses 1 life and you gain 1 life" (CR 508.5, 119.3) of "whenever [a creature] you control attacks": the defending
/// player of the creature that attacked, the trigger's subject, not of the ability's source. The gain does not depend on the loss.
/// Brutal Hordechief, Campaign of Vengeance and Fumulus, the Infestation print it.
pub fn defending_player_of_attacker_loses_1_you_gain_1(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(attacker) = item.subject.object() else { return Ok(()) };
    if let Some(defending) = g.defending_player(attacker) {
        g.lose_life(defending, 1);
    }
    g.gain_life(item.controller, 1);
    Ok(())
}

/// "Exile this [permanent]" (CR 701.13a) as the whole of an ability: its source, if it is still the permanent it was (CR 400.7), so one
/// that has died since stays in the graveyard. Molten Firebird and Ivory Gargoyle print it.
pub fn exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.exile_all(&[item.object]);
    Ok(())
}

/// "Exile this [permanent] and target [permanent]" (CR 608.2b, 701.13a): the source is exiled whatever became of the target, and the
/// target is exiled only if it is still legal as the ability resolves. A target that is the source itself is exiled once. Giant
/// Trap Door Spider, Hunting Kavu and Mangara of Corondor print it.
pub fn exile_this_and_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut all = vec![item.object];
    if let Some(permanent) = crate::targets::object(g, item, 0)
        && permanent != item.object
    {
        all.push(permanent);
    }
    g.exile_all(&all);
    Ok(())
}

/// "Return the exiled card(s) to the battlefield under [their] owner's control" (CR 607.2a, 110.2a): every card exiled
/// with the ability's source, together (CR 101.4), each under its owner's control; an Aura among them chooses what it
/// enchants as it enters (CR 303.4f). The cards are new objects (CR 400.7). Oblivion Ring, Worldgorger Dragon, Parallax
/// Wave ("each player returns ... all cards they own exiled with it") and Touch the Spirit Realm print it.
pub fn return_exiled_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<(ObjectId, PlayerId)> = g.exiled_with(g.linked(item)).into_iter().map(|card| (card, g.obj(card).owner)).collect();
    if !cards.is_empty() {
        g.put_all_onto_battlefield(&cards)?;
    }
    Ok(())
}

/// "Turn the exiled card face up. If it's a creature card, put it onto the battlefield under your control." (CR 406.3, 607.2a): every
/// card exiled with the ability's source (CR 607.3), then the creature cards among them together (CR 101.4), under the control of the
/// ability's controller, who need not be the player that exiled them. Being turned face up in exile triggers nothing that asks for a
/// permanent turned face up; any other card stays in exile, face up (the rulings). Summoner's Egg and Clone Shell print it.
pub fn turn_exiled_card_up_creature_onto_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    g.turn_exiled_face_up(&cards);
    g.end_sentence();
    let creatures: Vec<(ObjectId, PlayerId)> =
        cards.into_iter().filter(|&card| g.chars(card).is(CardType::Creature)).map(|card| (card, item.controller)).collect();
    if !creatures.is_empty() {
        g.put_all_onto_battlefield(&creatures)?;
    }
    Ok(())
}

/// "The exiled card's owner creates an X/X [token], where X is the mana value of the exiled card" (CR 607.2a, 111.4): the
/// cards exiled with the ability's source, as `exile_first_target_with_this` or `exile_with` linked them; with none exiled,
/// no one creates anything. When the linked ability exiled more than one (it triggered again, Panharmonicon), "the exiled
/// card" is each of them (CR 607.3): X is the sum of all their mana values, and each player who owns one of them creates
/// one such token, together (CR 101.4) - Skyclave Apparition's rulings. The token is `token` X/X as it is made (CR 111.4:
/// the effect that creates it defines its characteristics, and those are its copiable values, CR 707.2), never a 0/0 for
/// a moment, so what triggers on it entering sees an X/X; it is what the ability's text says, a text change of it included
/// (CR 612.4, `tokens::create_sized`). Skyclave Apparition (a blue Illusion) and Severance Priest (a white Spirit) print it.
pub fn exiled_cards_owner_creates_x_x(g: &mut dyn Game, item: &StackItem, token: &'static CardDef) -> Result<(), Suspend> {
    let cards = g.exiled_with(g.linked(item));
    if cards.is_empty() {
        return Ok(());
    }
    let x: i32 = cards.iter().map(|&card| g.mana_value(card) as i32).sum();
    let mut owners: Vec<PlayerId> = Vec::new();
    for &card in &cards {
        let owner = g.obj(card).owner;
        if !owners.contains(&owner) {
            owners.push(owner);
        }
    }
    let values = crate::tokens::sized_values(g, item.object, token, (x, x));
    let tokens: Vec<(Copiable, PlayerId)> = owners.into_iter().map(|owner| (values, owner)).collect();
    g.create_token_copies_together(&tokens)?;
    Ok(())
}

/// "Return target [card] from your graveyard to the battlefield" (CR 110.2a): the first target, under the controller of the
/// spell or ability, untapped; nothing if it is no longer a legal target (CR 608.2b), which for a lone required target
/// means the spell or ability does not resolve at all. Emptiness, Moira, Urborg Haunt, Ral Zarek, Guest Lecturer's −2, Primary Research,
/// Recurring Nightmare, Restoration Seminar and Unearth print it.
pub fn return_first_target_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = crate::targets::object(g, item, 0) {
        g.put_onto_battlefield(card, item.controller, false)?;
    }
    Ok(())
}

/// "Exile target creature. Its controller gains life equal to its power." (CR 406.2, 119.3, 608.2h): the first target, if it is
/// still legal, its power and its controller read as it leaves the battlefield. A power below zero gains none (CR 107.1b,
/// `Game::gain_life`). Swords to Plowshares, Solitude and Captain Marvel, Shooting Star print it.
pub fn exile_first_target_its_controller_gains_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let power = crate::targets::power_or_last_known(g, creature);
    let controller = g.controller(creature);
    g.exile(creature);
    g.gain_life(controller, power);
    Ok(())
}

/// "Return target [card] from your graveyard to the battlefield with N [kind] counters on it" (CR 614.1c, 122.6), where KIND is
/// `CounterKind::X as usize`: the first target, under the controller of the spell or ability, untapped and entering with the counters,
/// so it is never on the battlefield without them (a finality counter then exiles it instead of letting it die, CR 122.1h); nothing if
/// it is no longer a legal target (CR 608.2b), which also reads "up to one target" with none chosen. Rite of the Moth and Yuna, Hope
/// of Spira (a finality counter), Evil Reawakened (two +1/+1 counters), Prison Break (one), Metamorphosis Fanatic (a lifelink counter)
/// and Season of the Burrow (an indestructible counter) print it.
pub fn return_first_target_to_battlefield_with_counters<const KIND: usize, const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = crate::targets::object(g, item, 0) {
        g.put_onto_battlefield_with_counters(card, item.controller, false, &[(CounterKind::ALL[KIND], N)])?;
    }
    Ok(())
}

/// "Return target [card] from your graveyard to the battlefield tapped" (CR 110.2a): `return_first_target_to_battlefield`, but the
/// card enters tapped. Deadly Plot's second mode, Glimpse the Core's, Helping Hand and Phoenix Down print it.
pub fn return_first_target_to_battlefield_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = crate::targets::object(g, item, 0) {
        g.put_onto_battlefield(card, item.controller, true)?;
    }
    Ok(())
}

/// "Return [target cards] from your graveyard to the battlefield" / "put [target cards] onto the battlefield under your control"
/// (CR 110.2a): the targets still legal as it resolves (CR 608.2b) enter together under your control (CR 101.4).
/// Agadeem's Awakening, The Rise of Sozin (Fire Lord Sozin), Dewdrop Cure and Proclamation of Rebirth print it.
pub fn return_targets_to_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = crate::targets::legal_objects(g, item).into_iter().map(|c| (c, you)).collect();
    g.put_all_onto_battlefield(&cards)?;
    Ok(())
}

/// "Return [target cards] to the battlefield tapped under their owners' control" (CR 110.2a, 110.5): the targets still legal as it
/// resolves (CR 608.2b) enter together (CR 101.4). The permanents that entered. Sudden Salvation prints it, and Brought Back of cards
/// in your own graveyard.
pub fn return_targets_to_battlefield_tapped_under_their_owners(g: &mut dyn Game, item: &StackItem) -> Result<Vec<ObjectId>, Suspend> {
    let cards: Vec<(ObjectId, PlayerId, bool)> = crate::targets::legal_objects(g, item).into_iter().map(|c| (c, g.obj(c).owner, true)).collect();
    Ok(g.put_all_onto_battlefield_as(&cards)?.into_iter().filter(|&c| g.is_on_battlefield(c)).collect())
}

/// "Return [up to N] target [creature cards] from your graveyard to the battlefield. Put a +1/+1 counter on each of them" (CR 110.2a,
/// 122.1): the targets still legal enter under your control (CR 608.2b, 110.2a), all at once; then, as the next sentence (CR 608.2c),
/// one +1/+1 counter goes on each that did enter - a new object each (CR 400.7), one instruction (CR 122.6). A card a replacement
/// effect sent elsewhere (Containment Priest's exile) never became one of them. Scout for Survivors and Smile at Death print it.
pub fn return_targets_to_battlefield_with_plus_one_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards: Vec<(ObjectId, PlayerId)> = crate::targets::legal_objects(g, item).into_iter().map(|c| (c, you)).collect();
    let entered = g.put_all_onto_battlefield(&cards)?;
    g.end_sentence();
    let counters: Vec<(ObjectId, CounterKind, i32)> = entered.into_iter().filter(|&id| g.is_on_battlefield(id)).map(|id| (id, CounterKind::PlusOne, 1)).collect();
    g.add_counters_together(&counters);
    Ok(())
}

/// "This source deals damage to any target and damage to you" (CR 608.2b-c, 120.4b): one instruction, both hits simultaneous.
/// Psionic Blast and Spicy Oatmeal Pizza use this recipe; the resolving item has one mandatory target.
pub fn damage_target_and_you<const TARGET: u32, const YOU: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = g.state().target(item, 0);
    g.damage_together(&[(item.object, target, TARGET), (item.object, Target::Player(item.controller), YOU)]);
    Ok(())
}

/// The source deals damage to a target and to itself in the same instruction (CR 608.2c, 120.4).
/// Psionic Entity and the ability granted by Psionic Sliver use this recipe.
pub fn damage_target_and_source<const TARGET: u32, const SOURCE: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let target = g.state().target(item, 0);
    g.damage_together(&[(item.object, target, TARGET), (item.object, Target::Object(item.object), SOURCE)]);
    Ok(())
}

/// "[This source] deals `damage` damage to [a target] and you gain `life` life" (CR 120.3, 119.1): the first target, if it is
/// still legal (CR 608.2b), is dealt the damage by the resolving object (as it last was if it has left, CR 113.7a). The gain,
/// a fixed amount that does not use the target, is made whenever this resolves: an item with that target alone never resolves
/// once it is illegal, and a mode of a modal spell still resolving for another mode's target gains it anyway (CR 608.2b), as
/// `target_player_loses_life_you_gain_life` does. Which targets are allowed is the card's own spell or ability. Lightning
/// Helix, Phlage, Titan of Fire's Fury and Demonic Pact print it with equal amounts; Knockout Blow deals 4 and gains 2.
pub fn damage_target_and_gain_life(g: &mut dyn Game, item: &StackItem, damage: u32, life: i32) -> Result<(), Suspend> {
    if g.target_legal(item, 0) {
        g.damage(item.object, item.target(0), damage);
    }
    g.gain_life(item.controller, life);
    Ok(())
}

/// "This deals `N` damage to target creature. You gain life equal to the excess damage dealt this way" (Razor Rings, Cramped
/// Vents): all the excess the damage itself reports, on whatever it was really dealt to, after damage already marked, replacement
/// and prevention (CR 120.10). No excess gains nothing (CR 119.3).
pub fn damage_target_and_gain_the_excess<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let excess = g.damage_result(item.object, item.target(0), N).excess();
    g.gain_life(item.controller, excess as i32);
    Ok(())
}

/// "Change the target of target spell or ability with a single target" (CR 115.7a): the first target of the resolving spell or
/// ability is a spell or ability on the stack whose target its controller changes to another legal one as this resolves, and
/// the target is not changed if there is no other legal choice. A target no longer legal is not changed (CR 608.2b): a mode of a
/// modal spell still resolves for another mode's legal target (Return the Favor). Untimely Malfunction, Bolt Bend and,
/// of a spell that targets only it, Torchling print it.
pub fn change_first_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !g.target_legal(item, 0) {
        return Ok(());
    }
    g.change_target(item.target(0), item.controller)
}

/// "This source deals N damage to each creature and each player" (CR 608.2c, 120.4): all recipients
/// are damaged together, including both players and creatures controlled by either. Pestilence and Encounter the Unknown print it.
pub fn damage_each_creature_and_player<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_creature_and_player_n(g, item, N);
    Ok(())
}

/// `damage_each_creature_and_player` for an amount worked out as the effect resolves, not printed: Volcanic Eruption deals
/// damage equal to the number of Mountains put into a graveyard this way.
pub fn damage_each_creature_and_player_n(g: &mut dyn Game, item: &StackItem, n: u32) {
    let mut hits: Vec<(ObjectId, Target, u32)> =
        creatures_on_the_battlefield(g).into_iter().map(|id| (item.object, Target::Object(id), n)).collect();
    hits.extend(g.state().apnap().map(|p| (item.object, Target::Player(p), n)));
    g.damage_together(&hits);
}

/// "Target spell or permanent becomes [color]" (CR 611.2a, 613.1e): the target's colors are set to `COLOR`, read through the
/// words of the effect's text, indefinitely (CR 105.3: mana symbols are unchanged); it follows a permanent spell onto the
/// battlefield (CR 400.7a). Chaoslace, Deathlace, Lifelace, Purelace and Thoughtlace print it, each with its color.
pub fn target_becomes_color<const COLOR: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let colors = g.words(item.object).colors(ColorSet::of(Color::ALL[COLOR as usize]));
    g.add_effect(item.object, object, EffectKind::SetColors(colors), Duration::Indefinite);
    Ok(())
}

/// "[This] deals N damage divided as you choose among [targets]" as the whole effect (CR 601.2d, 608.2b): `damage_divided`, each
/// target still legal dealt the share announced for it. Twin Bolt, Pyrokinesis, Fire Covenant and Arrow Volley Trap print it.
pub fn damage_divided_among_targets(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::damage_divided(g, item);
    Ok(())
}

/// "[This spell] deals `n` damage to each creature" (Pyroclasm, Fiery Confluence, Avengers Disassembled): one damage event
/// for every creature on the battlefield as the effect is carried out (CR 608.2c), all dealt together.
pub fn damage_each_creature(g: &mut dyn Game, item: &StackItem, n: u32) {
    damage_each_creature_dealt(g, item, n);
}

/// "[This spell] deals `n` damage to each creature your opponents control" (CR 608.2c, 120.2): one damage event for every
/// creature an opponent of the resolving item's controller controls as the effect is carried out, all dealt together.
/// Iroh's Demonstration and Easy Pickings (Glóin the Mighty) print it.
pub fn damage_each_creature_opponents_control(g: &mut dyn Game, item: &StackItem, n: u32) {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && opponents.contains(&g.controller(id)))
        .map(|id| (item.object, Target::Object(id), n))
        .collect();
    g.damage_together(&hits);
}

/// "[This] deals `n` damage to each creature defending player controls" (CR 508.5, 120.2): one damage event for every creature
/// controlled by the player `item`'s attacking source attacks as the effect is carried out, all dealt together. Lord of
/// Shatterskull Pass (6), Ronin Cliffrider (1) and Swathcutter Giant (1) print it.
pub fn damage_each_creature_defending_player_controls(g: &mut dyn Game, item: &StackItem, n: u32) {
    let Some(defender) = g.defending_player(item.object) else { return };
    damage_each_creature_that_player_controls(g, item, defender, n);
}

/// "[This] deals `n` damage to each creature that player controls" (CR 120.2, 608.2h): one damage event for every creature `player`
/// controls as the effect is carried out, all dealt together by `item`'s source, as it last existed if it has left (CR 113.7a).
/// Balefire Dragon (that much) and Shockmaw Dragon (1) print it.
pub fn damage_each_creature_that_player_controls(g: &mut dyn Game, item: &StackItem, player: PlayerId, n: u32) {
    let hits: Vec<(ObjectId, Target, u32)> = g
        .permanents_of(player)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| (item.object, Target::Object(id), n))
        .collect();
    g.damage_together(&hits);
}

/// "[This] deals `n` damage to target player or planeswalker and each creature that player or that planeswalker's controller
/// controls" (CR 120.3), the target the item's first: one damage event for the target and each such creature, all dealt together. A
/// planeswalker that is a creature too is dealt it once. Bonfire of the Damned and Heart of Bogardan print it, each with its own X.
pub fn damage_target_and_each_creature_its_player_controls(g: &mut dyn Game, item: &StackItem, n: u32) {
    let target = g.state().target(item, 0);
    let controller = match target {
        Target::Player(player) => player,
        Target::Object(planeswalker) => g.controller(planeswalker),
        _ => return,
    };
    let creatures = g.permanents_of(controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && target != Target::Object(id));
    let hits: Vec<(ObjectId, Target, u32)> = std::iter::once(target).chain(creatures.map(Target::Object)).map(|hit| (item.object, hit, n)).collect();
    g.damage_together(&hits);
}

/// "[This spell] deals `n` damage to each opponent and each creature they control" (CR 608.2c, 120.2): one damage event for
/// each opponent of the resolving item's controller and each creature one controls, all dealt together. Delayed Blast
/// Fireball, Soul Immolation and Khan, Despot by Design print it.
pub fn damage_each_opponent_and_each_creature_they_control(g: &mut dyn Game, item: &StackItem, n: u32) {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let creatures: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && opponents.contains(&g.controller(id)))
        .collect();
    let hits: Vec<(ObjectId, Target, u32)> = opponents
        .iter()
        .map(|&p| Target::Player(p))
        .chain(creatures.into_iter().map(Target::Object))
        .map(|target| (item.object, target, n))
        .collect();
    g.damage_together(&hits);
}

/// "[It] deals `n` damage to each opponent and each planeswalker they control" (CR 608.2c, 120.2): one damage event for each
/// opponent of the resolving item's controller and each planeswalker one controls, all dealt together. Kumano Faces Kakkazan and
/// Cavalier of Flame print it.
pub fn damage_each_opponent_and_each_planeswalker_they_control(g: &mut dyn Game, item: &StackItem, n: u32) {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let walkers: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Planeswalker) && opponents.contains(&g.controller(id)))
        .collect();
    let hits: Vec<(ObjectId, Target, u32)> = opponents
        .iter()
        .map(|&p| Target::Player(p))
        .chain(walkers.into_iter().map(Target::Object))
        .map(|target| (item.object, target, n))
        .collect();
    g.damage_together(&hits);
}

/// "[It] deals `n` damage to each opponent and each creature and planeswalker they control" (CR 608.2c, 120.2): one damage
/// event for each opponent of the resolving item's controller and each permanent one controls that is a creature or a
/// planeswalker (one that is both is dealt the damage once), all dealt together. End the Festivities and Goblin Chainwhirler
/// print it.
pub fn damage_each_opponent_and_each_creature_and_planeswalker_they_control(g: &mut dyn Game, item: &StackItem, n: u32) {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let permanents: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| (g.chars(id).is(CardType::Creature) || g.chars(id).is(CardType::Planeswalker)) && opponents.contains(&g.controller(id)))
        .collect();
    let hits: Vec<(ObjectId, Target, u32)> = opponents
        .iter()
        .map(|&p| Target::Player(p))
        .chain(permanents.into_iter().map(Target::Object))
        .map(|target| (item.object, target, n))
        .collect();
    g.damage_together(&hits);
}

/// "[This spell] deals `n` damage to each non-[subtype] creature" (CR 608.2c, 120.2): one damage event for every creature on
/// the battlefield without `subtype` as the effect is carried out, all dealt together. The caller reads the subtype through
/// the words of the object whose text names it (`g.words(item.object).subtype(..)`, CR 612). Desolation of Smaug (non-Dragon)
/// and Chandra, Awakened Inferno (non-Elemental) print it.
pub fn damage_each_creature_not_of_subtype(g: &mut dyn Game, item: &StackItem, subtype: Subtype, n: u32) {
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && !chars.has_subtype(subtype)
        })
        .map(|id| (item.object, Target::Object(id), n))
        .collect();
    g.damage_together(&hits);
}

/// "[This spell] deals `n` damage to each creature and each planeswalker" (Brotherhood's End, Storm's Wrath, Burn Down the
/// House, Temporal Firestorm, Dragonback Assault, Invasion of Karsus, Star of Extinction, Underworld Fires, Calamitous
/// Cave-In): one damage event for every creature and planeswalker on the battlefield as the effect is carried out (CR 608.2c),
/// each permanent once even when it is both, all dealt together. Damage to a planeswalker removes loyalty counters (CR 306.8).
pub fn damage_each_creature_and_planeswalker(g: &mut dyn Game, item: &StackItem, n: u32) {
    damage_each_creature_and_planeswalker_where(g, item, n, |_, _| true);
}

/// "[This] deals `n` damage to each creature and planeswalker [some players] control": `damage_each_creature_and_planeswalker`
/// over the creatures and planeswalkers `counts` accepts as the effect is carried out (CR 608.2c), all dealt together (CR
/// 120.3). Fulminous Forte ("each creature and planeswalker your opponents control") and Incinerator of the Guilty ("each
/// creature and planeswalker that player controls") print it.
pub fn damage_each_creature_and_planeswalker_where(g: &mut dyn Game, item: &StackItem, n: u32, counts: impl Fn(&dyn Game, ObjectId) -> bool) {
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| {
            let chars = g.chars(id);
            (chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)) && counts(g, id)
        })
        .map(|id| (item.object, Target::Object(id), n))
        .collect();
    g.damage_together(&hits);
}

/// "[This] deals `n` damage to each creature with flying and each player" (Hurricane's X, Ifh-Bíff Efreet's 1): one damage
/// event for every creature with flying on the battlefield as the effect is carried out (CR 608.2c) and every player, in
/// APNAP order, all dealt together (CR 120.3).
pub fn damage_each_creature_with_flying_and_each_player(g: &mut dyn Game, item: &StackItem, n: u32) {
    damage_each_creature_where_and_each_player(g, item, n, |g, id| g.chars(id).keywords.has(Keyword::Flying));
}

/// "[This] deals `N` damage to each creature with flying and each player" as a spell's or ability's whole effect:
/// `damage_each_creature_with_flying_and_each_player` for a printed number. Cloudthresher (2), Ifh-Bíff Efreet (1) and Claws of
/// Wirewood (3) print it.
pub fn deals_to_each_creature_with_flying_and_each_player<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_creature_with_flying_and_each_player(g, item, N);
    Ok(())
}

/// "[This] deals N damage to each creature without flying": one damage event for every creature without flying on the
/// battlefield as the effect is carried out, all dealt together (CR 608.2c, 120.3). Seismic Rupture and Shard Phoenix print it.
pub fn damage_each_creature_without_flying<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_each_creature_without_flying_n(g, item, N)
}

/// `damage_each_creature_without_flying` for an amount that is not printed: the X of Earth (Heaven) and of Martyr of Ashes.
pub fn damage_each_creature_without_flying_n(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    damage_each_creature_where(g, item, n, |g, id| !g.chars(id).keywords.has(Keyword::Flying));
    Ok(())
}

/// "[This] deals `n` damage to each creature without flying and each player": Earthquake and Molten Disaster print it with X,
/// Hammerfist Giant with 4 and Warmonger with 1.
pub fn damage_each_creature_without_flying_and_each_player(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    damage_each_creature_where_and_each_player(g, item, n, |g, id| !g.chars(id).keywords.has(Keyword::Flying));
    Ok(())
}

/// "[This] deals `n` damage to each creature with flying": the source too, if it has flying. Heaven and Silklash Spider print it
/// with X, Tumble with 6, Scattershot Archer and Spitting Spider with 1, and Skyreaping with the devotion to green.
pub fn damage_each_creature_with_flying(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    damage_each_creature_where(g, item, n, |g, id| g.chars(id).keywords.has(Keyword::Flying));
    Ok(())
}

/// "[This creature] deals `n` damage to each other creature with flying": never the source, which has flying itself.
/// Harbinger of the Hunt (1) and Scourge of Kher Ridges (6) print it.
pub fn damage_each_other_creature_with_flying(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    damage_each_creature_where(g, item, n, |g, id| id != item.object && g.chars(id).keywords.has(Keyword::Flying));
    Ok(())
}

/// "[This] deals `n` damage to each [such] creature", for the creatures that pass `which`: one damage event for all of them, the
/// ones on the battlefield as the effect is carried out (CR 608.2c), dealt together (CR 120.3). Every "each creature with
/// flying" and "each creature without flying" above is it.
pub fn damage_each_creature_where(g: &mut dyn Game, item: &StackItem, n: u32, which: impl Fn(&dyn Game, ObjectId) -> bool) {
    let hits: Vec<(ObjectId, Target, u32)> =
        creatures_on_the_battlefield(g).into_iter().filter(|&id| which(g, id)).map(|id| (item.object, Target::Object(id), n)).collect();
    g.damage_together(&hits);
}

/// `damage_each_creature_where` and each player, in APNAP order, all dealt together in the one event (CR 120.3).
pub fn damage_each_creature_where_and_each_player(g: &mut dyn Game, item: &StackItem, n: u32, which: impl Fn(&dyn Game, ObjectId) -> bool) {
    let mut hits: Vec<(ObjectId, Target, u32)> =
        creatures_on_the_battlefield(g).into_iter().filter(|&id| which(g, id)).map(|id| (item.object, Target::Object(id), n)).collect();
    hits.extend(g.state().apnap().map(|player| (item.object, Target::Player(player), n)));
    g.damage_together(&hits);
}

/// `damage_each_creature`, answering which creatures were actually dealt damage by it (CR 120.3), for "a creature dealt
/// damage this way" (Anger of the Gods, Pyroclasm's kin). They are read from the damage events the resolution recorded, so a
/// creature whose damage was prevented is not among them and one a redirection sent the damage to (CR 614.9, Ancient
/// Adamantoise) is, once however many times it was dealt damage.
pub fn damage_each_creature_dealt(g: &mut dyn Game, item: &StackItem, n: u32) -> Vec<ObjectId> {
    let hits: Vec<(ObjectId, Target, u32)> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| g.chars(id).is(CardType::Creature))
        .map(|id| (item.object, Target::Object(id), n))
        .collect();
    let before = g.history().head() as usize;
    g.damage_together(&hits);
    let mut dealt = crate::history::permanents_dealt_damage_by(g.history(), item.object, before);
    dealt.retain(|&id| g.chars(id).is(CardType::Creature));
    dealt
}

/// "[This] deals `n` damage to that player": the player a trigger fired about (`Fired::about(Target::Player(..))`, its
/// subject), dealt by the ability's source, as it last was if it has left (CR 113.7a, 608.2h). Burning-Tree Shaman, Harsh
/// Mentor and Immolation Shaman print it.
pub fn damage_that_player(g: &mut dyn Game, item: &StackItem, n: u32) -> Result<(), Suspend> {
    if let Target::Player(p) = item.subject {
        g.damage(item.object, Target::Player(p), n);
    }
    Ok(())
}

/// "Target player loses `N` life" and "target opponent loses `N` life" (CR 119.3): the first target, which loses nothing if it is no longer
/// a legal target (CR 608.2b). Which players may be chosen is the card's own target. Sweettooth Witch (2), Dubious Delicacy (3) and Geralf's
/// Messenger (2, an opponent) print it.
pub fn target_player_loses_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    g.lose_life(player, N);
    Ok(())
}

/// "When this creature leaves the battlefield, that player gains `N` life" (CR 119.3, 607.1): "that player" is the target of the
/// source's enters ability (`targets::players_its_linked_ability_targeted`), whether or not that ability has resolved. Soul
/// Scourge (3) and Laquatus's Champion (6) print it.
pub fn that_targeted_player_gains_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gains: Vec<Together> =
        crate::targets::players_its_linked_ability_targeted(g, item).into_iter().map(|player| Together::Life { player, amount: N }).collect();
    g.together(&gains);
    Ok(())
}

/// "They can't gain life for the rest of the game" (CR 119.7, 611.2a): each of `players`, from now until the game ends, whatever becomes of
/// the ability's source; one instruction. Screaming Nemesis and Stigma Lasher print it.
pub fn cant_gain_life_for_the_rest_of_the_game(g: &mut dyn Game, item: &StackItem, players: &[PlayerId]) {
    instruction(g, |g| {
        for &player in players {
            g.add_effect(item.object, item.object, EffectKind::CantGainLife(player), Duration::Indefinite);
        }
    });
}

/// "That player loses `N` life" (CR 119.3): the player a trigger fired about (`Fired::about(Target::Player(..))`, its subject). Kai
/// Winn, Faithless Leader (3), Liesa, Shroud of Dusk (2) and Massacre Wurm (2) print it.
pub fn that_player_loses_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Player(player) = item.subject {
        g.lose_life(player, N);
    }
    Ok(())
}

/// "That player loses `N` life and you gain `N` life" (CR 119.3, 608.2c): the player a trigger fired about
/// (`Fired::about(Target::Player(..))`) loses the life, then the ability's controller gains it whether or not the loss happened.
/// Kambal, Consul of Allocation, Knights of the Black Rose, Trespasser's Curse and Accursed Witch's Infectious Curse print it.
pub fn that_player_loses_life_you_gain_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    g.lose_life(player, N);
    g.gain_life(item.controller, N);
    Ok(())
}

/// "Remove all counters from `permanent`" (CR 122.1, 122.8): every kind it has, all of each; how many came off, for "for each
/// counter removed this way". Vampire Hexmage (a target), Enchanted River's Grasp (the enchanted creature) and Sin, Unending
/// Cataclysm (the permanents chosen as it enters) print it.
pub fn remove_all_counters(g: &mut dyn Game, permanent: ObjectId) -> i32 {
    let mut removed = 0;
    for kind in CounterKind::ALL {
        let n = g.obj(permanent).counters(kind);
        removed += g.remove_counters(permanent, kind, n);
    }
    removed
}

/// "Remove all [kind] counters from this [permanent]" (CR 122.1), the kind `CounterKind::ALL[KIND]`: from the source as it is now; one
/// that has left the battlefield is a new object (CR 400.7) and nothing comes off. Energy Vortex, Force Bubble, Homarid and Tidal
/// Influence print it.
pub fn remove_all_counters_of_kind_from_this<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.remove_counters(item.object, CounterKind::ALL[KIND], i32::MAX);
    Ok(())
}

/// "Target creature can't be blocked this turn" (CR 509.1b, 611.2): the ability's first target, if it is still a legal target
/// as the ability resolves (CR 608.2b). An effect on the creature, not an ability it gains (CR 113.1a). Elvenking's Harper,
/// Manifold Key, Eardrum Rattler and Escape Tunnel print it.
pub fn target_creature_cant_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    }
    Ok(())
}

/// "Target creature gets +`P`/+`T` until end of turn and can't be blocked this turn" (CR 611.2a, 509.1b): both halves act on the
/// same target, and nothing happens if it is no longer a legal target as this resolves (CR 608.2b). Distortion Strike,
/// Taigam's Strike (+1/+0) and Temmet, Vizier of Naktamun (+1/+1) print it.
pub fn target_creature_gets_and_cant_be_blocked_this_turn<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        target_creature_gets::<P, T>(g, item)?;
        target_creature_cant_be_blocked_this_turn(g, item)
    })
}

/// "This creature can't be blocked this turn" (CR 509.1b, 611.2): an effect on the source creature itself, for as long as it stays the
/// same permanent (CR 611.2c, 400.7). Matterbending Mage and Snooping Page print it.
pub fn this_cant_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::CantBeBlocked, Duration::EndOfTurn);
    Ok(())
}

/// "This creature can't be blocked this combat" (CR 509.1b, 611.2a): an effect on the source creature that ends with this combat, so
/// a second combat of the turn judges it anew. Yuan Shao's Infantry, Canal Courier and Ma Chao print it.
pub fn this_cant_be_blocked_this_combat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::CantBeBlocked, Duration::EndOfCombat);
    Ok(())
}

/// "Target creature you control gains protection from the color of your choice until end of turn" (CR 702.16, 611.2c): the color
/// is chosen as this resolves, and nothing happens if the creature is no longer a legal target (CR 608.2b). Center Soul, Emerge
/// Unscathed and Mother of Runes print it.
pub fn target_creature_you_control_gains_protection_from_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let color = crate::choose_color(g, item.controller, item.object)?;
    g.add_effect(item.object, creature, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
    Ok(())
}

/// "Target creature gains protection from the color of your choice until end of turn" (CR 702.16, 611.2c): as
/// `target_creature_you_control_gains_protection_from_chosen_color`, the target being any creature. Stave Off, Stormscape
/// Master and Thornscape Master print it.
pub fn target_creature_gains_protection_from_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    target_creature_you_control_gains_protection_from_chosen_color(g, item)
}

/// "Target creature gains protection from [card type] until end of turn" (CR 702.16a, 611.2a), `TYPE` a `CardType` as `u8`: nothing
/// happens if the creature is no longer a legal target (CR 608.2b). Tel-Jilad Defiance (artifacts) and Seasoned Dungeoneer
/// (creatures) print it.
pub fn target_creature_gains_protection_from_type<const TYPE: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let types = CardType::ALL.iter().filter(|&&t| t as u8 == TYPE).fold(TypeSet::NONE, |set, &t| set.with(t));
    g.add_effect(item.object, creature, EffectKind::ProtectionFromTypes(types), Duration::EndOfTurn);
    Ok(())
}

/// "This creature gains protection from the color of your choice until end of turn" (CR 702.16a, 611.2a): the color is chosen as the
/// text is carried out (CR 608.2d). Cartel Aristocrat, Jareth, Knight of Dawn, Kami of the Painted Road, Pristine Skywise,
/// Rappelling Scouts and Resilient Wanderer print it.
pub fn this_creature_gains_protection_from_chosen_color(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let color = crate::choose_color(g, item.controller, item.object)?;
    g.add_effect(item.object, item.object, EffectKind::Protection(ColorSet::of(color)), Duration::EndOfTurn);
    Ok(())
}

/// "Creatures you control gain protection from the chosen color until end of turn" (CR 702.16a, 611.2c): the color is chosen first
/// (CR 608.2d), then `creatures_you_control_where_gain_protection` gives it to the creatures there at that moment. `only` is a color
/// the creatures must have, already read through the source's own words by the card (Brave the Elements' "white creatures",
/// CR 612.2); none means all of them (Glory).
pub fn creatures_you_control_gain_protection_from_chosen_color(g: &mut dyn Game, item: &StackItem, only: Option<Color>) -> Result<(), Suspend> {
    let color = crate::choose_color(g, item.controller, item.object)?;
    creatures_you_control_where_gain_protection(g, item, ColorSet::of(color), |g, id| only.is_none_or(|c| g.chars(id).colors.has(c)));
    Ok(())
}

/// "This creature gets +`P`/+`T` until end of turn and can't be blocked this turn" (CR 611.2a, 509.1b): one instruction of two
/// continuous effects from the ability's source on the same creature, both of which do nothing once it has left the battlefield
/// (CR 400.7). Otter-Penguin (+1/+2) and Merfolk Cave-Diver (+1/+0) print it.
pub fn this_gets_and_cant_be_blocked_this_turn<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        this_gets::<P, T>(g, item)?;
        this_cant_be_blocked_this_turn(g, item)
    })
}

/// "You and permanents you control gain hexproof until end of turn" (CR 702.11b, 702.11c, 611.2c): the player's hexproof, and
/// hexproof for each permanent its controller controls as it resolves, one instruction. Dawn's Truce,
/// Lazotep Plating and Surge of Salvation print it.
pub fn you_and_permanents_gain_hexproof_until_end_of_turn(g: &mut dyn Game, item: &StackItem) {
    let permanents = g.permanents_of(item.controller);
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::PlayerHexproof, Duration::EndOfTurn);
        for permanent in permanents {
            gain_until_end_of_turn(g, item.object, permanent, Keyword::Hexproof);
        }
    });
}

/// "the number of instant and sorcery cards in [a player's] graveyard" (CR 608.2h): counted as the ability resolves, so a
/// spell still on the stack is not among them. Invade the City and The Mouth of Sauron count it.
pub fn instant_and_sorcery_cards_in_graveyard(g: &dyn Game, player: PlayerId) -> i32 {
    g.state().graveyard_cards(player).filter(|&card| crate::library::instant_or_sorcery_card(g, card)).count() as i32
}

/// "`target` gains hexproof until end of turn" (CR 702.11b, 611.2a): a layer 6 keyword for the rest of the turn, from the
/// effect's source. Liliana the Faultless, Octopus Form, Shore Up and Snakeskin Veil print it.
pub fn gain_hexproof_until_end_of_turn(g: &mut dyn Game, source: ObjectId, target: ObjectId) {
    gain_until_end_of_turn(g, source, target, Keyword::Hexproof);
}

/// "`target` gains lifelink until end of turn" (CR 702.15, 611.2a): a layer 6 keyword for the rest of the turn, from the
/// effect's source. Gix's Command, Archenemy's Charm, Hardened Academic and Obsessive Pursuit print it.
pub fn gain_lifelink_until_end_of_turn(g: &mut dyn Game, source: ObjectId, target: ObjectId) {
    gain_until_end_of_turn(g, source, target, Keyword::Lifelink);
}

/// "It gains haste" with no duration (CR 611.2a, 613.1f): a layer 6 keyword for as long as the object stays the object it is
/// (a new one, CR 400.7, has none). Anzrag's Rampage, Sneak Attack, Through the Breach, Emperor of Bones, Goryo's Vengeance,
/// Earthbend, unearth, encore and Chandra, Acolyte of Flame print it.
pub fn gain_haste(g: &mut dyn Game, source: ObjectId, object: ObjectId) {
    g.add_effect(source, object, EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])), Duration::Indefinite);
}

/// "`target` gains indestructible until end of turn" (CR 702.12b, 611.2a): a layer 6 keyword for the rest of the turn, from the
/// effect's source. Arwen, Mortal Queen, Cecil, Dark Knight, Crumb and Get It, Divine Resilience, Iron Shield Elf, Revitalizing Repast, Ursine
/// Monstrosity and Boros Charm print it.
pub fn gain_indestructible_until_end_of_turn(g: &mut dyn Game, source: ObjectId, target: ObjectId) {
    gain_until_end_of_turn(g, source, target, Keyword::Indestructible);
}

/// "Target creature gains indestructible until end of turn" (CR 702.12b, 611.2a), the creature being the ability's first target;
/// nothing if it is no longer a legal target as the spell or ability resolves (CR 608.2b). Valorous Stance's first mode,
/// Burdened Stoneback and Without Weakness (a creature you control) print it.
pub fn target_creature_gains_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Indestructible]).0 }>(g, item)
}

/// "Target creature gains deathtouch and indestructible until end of turn" (CR 702.2b, 702.12b, 611.2a): one layer 6 change for the rest
/// of the turn, the creature being the ability's first target; nothing if it is no longer a legal target as the spell resolves (CR 608.2b).
/// Alesha's Legacy (a creature you control) and Offer Immortality print it.
pub fn target_creature_gains_deathtouch_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Deathtouch, Keyword::Indestructible]).0 }>(g, item)
}

/// "Target creature gains double strike until end of turn" (CR 702.4, 611.2a), the creature (or other permanent) being the
/// ability's first target; nothing if it is no longer a legal target as the spell or ability resolves (CR 608.2b). Raking Claws,
/// Boros Charm's third mode and Pride of the Road's max speed ability print it.
pub fn target_gains_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::DoubleStrike]).0 }>(g, item)
}

/// "This creature gains [a keyword] until end of turn. Tap it." (CR 611.2a, 701.26a): if the ability's source is still on the
/// battlefield as the permanent it was (CR 400.7), it gains the keyword for the rest of the turn, then it is tapped. The tap is
/// the ability's own instruction, not its cost, so the ability can be activated while it is tapped already (Underrealm Lich's
/// ruling). The two wrappers below are the fn pointers an ability's effect takes.
pub fn this_gains_then_tap(g: &mut dyn Game, item: &StackItem, keyword: Keyword) -> Result<(), Suspend> {
    let creature = item.object;
    if crate::targets::permanent(g, creature) {
        gain_until_end_of_turn(g, creature, creature, keyword);
        g.tap(creature);
    }
    Ok(())
}

/// "This creature gains indestructible until end of turn. Tap it." (CR 702.12b): `this_gains_then_tap` for indestructible.
/// Iron-Shield Elf, Soul of Windgrace and Underrealm Lich print it.
pub fn this_gains_indestructible_then_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_then_tap(g, item, Keyword::Indestructible)
}

/// "This creature gains hexproof until end of turn. Tap it." (CR 702.11b): `this_gains_then_tap` for hexproof. Dream Trawler
/// prints it.
pub fn this_gains_hexproof_then_tap(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_then_tap(g, item, Keyword::Hexproof)
}

/// "`target` becomes a [creature type] in addition to its other types until end of turn" (CR 205.1b, 611.2a, 613.1d): a layer 4
/// effect from `source` that adds the subtype, read through the words of the source's text (CR 612) so a text-changing effect
/// changes it. Sarkhan, Dragon Ascendant and Enter the Avatar State print it.
pub fn becomes_subtype_until_end_of_turn(g: &mut dyn Game, source: ObjectId, target: ObjectId, subtype: Subtype) {
    let subtype = g.words(source).subtype(subtype);
    g.add_effect(source, target, EffectKind::AddSubtype(subtype), Duration::EndOfTurn);
}

/// "If this permanent is an enchantment" (CR 603.4), as a triggered ability's condition: as it is now, or as it last was on the
/// battlefield once it has left (CR 608.2h). Of two such triggers waiting, the first to resolve makes the other do nothing. The Hidden,
/// Opal and Veiled enchantments of Urza's block, Lurking Jackals and Lurking Skirge print it.
pub fn this_is_an_enchantment(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).is(CardType::Enchantment)
}

/// "If this permanent is a creature" (CR 603.4, 602.5b), as a triggered ability's condition or an activation restriction: as it is now, or
/// as it last was on the battlefield once it has left (CR 608.2h). Hidden Stag and Chronatog Totem print it.
pub fn this_is_a_creature(q: &dyn Query, asker: &Asker) -> bool {
    q.chars(asker.source).is(CardType::Creature)
}

/// "This enchantment becomes a [power]/[toughness] [creature type] creature with [keywords and protection from colors]" (CR 205.1a,
/// 611.2a, 613.1d, 613.1f, 613.4b), with no end: creature is its only card type from then on, so it is an enchantment no longer,
/// its supertypes and the abilities it has stay, and its color is unchanged. The creature type is read through the words of its
/// own text (CR 612); `protection` is the colors as they are now. Nothing if it has left the battlefield (CR 400.7). Opal Guardian
/// and Opal Titan print it.
pub fn this_becomes_only_a_creature(g: &mut dyn Game, item: &StackItem, creature_type: Subtype, (power, toughness): (i32, i32), keywords: Keywords, protection: ColorSet) {
    becomes_creature_with_protection(g, item, &CreatureForm { keywords, ..CreatureForm::new(power, toughness, &[creature_type]) }, protection);
}

/// "Put `COUNTERS` +1/+1 counters on target creature. It gains [keywords] until end of turn" (CR 122.1, 611.2a, 608.2c): the first
/// target, if it is still a legal target (CR 608.2b), gets the counters and then, as a second instruction, the keywords for the rest of
/// the turn; `KEYWORDS` is a `Keywords` as `u128` (`Keywords::of(&[Keyword::Lifelink]).0`). With no target chosen (an "up to one")
/// nothing happens. Bard the Bowman (lifelink), Thranduil's Company (two counters, vigilance), Tam's Resistance (vigilance) and
/// Fateshaper Aspirant's second mode (vigilance and indestructible) print it.
pub fn plus_one_counters_on_first_target_that_gains_until_end_of_turn<const COUNTERS: i32, const KEYWORDS: u128>(
    g: &mut dyn Game,
    item: &StackItem,
) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, COUNTERS);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
    Ok(())
}

/// "Put `COUNTERS` +1/+1 counters on [this creature]. It gains [keywords] until end of turn" (CR 122.1, 611.2a, 608.2c): the
/// ability's source, and only while it is still the object that was on the battlefield (CR 400.7); the counters, then as a second
/// instruction the keywords for the rest of the turn. `KEYWORDS` is a `Keywords` as `u128`
/// (`Keywords::of(&[Keyword::DoubleStrike]).0`). Pacesetter Paragon (one counter, double strike) and Rough Rhino Cavalry (two
/// counters, trample) print it.
pub fn plus_one_counters_on_this_that_gains_until_end_of_turn<const COUNTERS: i32, const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::PlusOne, COUNTERS);
    g.end_sentence();
    g.add_effect(item.object, item.object, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
    Ok(())
}

/// "Whenever one or more [creatures] ... attack, they gain [keywords] until end of turn" (CR 603.2c, 611.2c): "they" are the
/// creatures that set the `once_per_batch` ability off, those still on the battlefield as it resolves, whoever controls them then,
/// and whatever they have become. `KEYWORDS` is a `Keywords` as `u128`. Angelic Guardian and Tyvar the Bellicose print it.
pub fn they_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let they = g.event_objects(item).to_vec();
    instruction(g, |g| {
        for creature in they {
            if g.is_on_battlefield(creature) {
                g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
            }
        }
    });
    Ok(())
}

/// "`target` gains [a keyword] until end of turn" (CR 611.2a): a layer 6 keyword for the rest of the turn, from the effect's
/// source. Creeping Tar Pit, Immolation Shaman and Kappa Cannoneer print it inside a longer instruction ("can't be blocked
/// this turn", "gains menace"); the `this_gains_*` below are the abilities that only give it. A landwalk names a land type, a word of
/// the source's text (CR 612.2): Tattermunge Duo's "gains forestwalk".
pub fn gain_until_end_of_turn(g: &mut dyn Game, source: ObjectId, target: ObjectId, keyword: Keyword) {
    let gains = EffectKind::AddKeywords(Keywords::of(&[keyword]));
    // No text reads anything but its printed words until one has been changed (`GameState::text_changed`).
    let gains = if g.state().text_changed { gains.worded(g.words(source)) } else { gains };
    g.add_effect(source, target, gains, Duration::EndOfTurn);
}

/// "Target creature you control gains vigilance and gets +X/+X until end of turn, where X is the number of creatures you control"
/// (CR 611.2a, 608.2h): X is counted once, as the ability resolves, the source included if it is still a creature you control,
/// and does not change later in the turn; nothing happens if the first target is no longer legal (CR 608.2b). Treeguard Duo
/// and Pollen-Shield Hare's Hare Raising print it.
pub fn first_target_gains_vigilance_and_gets_plus_x_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let x = crate::creatures_you_control(g, item.controller) as i32;
    instruction(g, |g| {
        gain_until_end_of_turn(g, item.object, creature, Keyword::Vigilance);
        crate::pump(g, item.object, creature, x, x);
    });
    Ok(())
}

/// "Target creature gains [keywords] until end of turn" (CR 611.2a, 608.2b): the ability's first target, a layer 6 keyword
/// grant for the rest of the turn from its source; nothing for a target no longer legal as the spell or ability resolves.
/// `KEYWORDS` is a `Keywords` as `u128` (`Keywords::of(&[Keyword::Trample]).0`); the named `target_..._gains_...` effects here
/// are this for one keyword set. Greenbelt Guardian (trample), Boros Charm and Raking Claws (double strike, through
/// `target_gains_double_strike`), Widow's Bite and Tal'Shiar Operative (deathtouch), Daily Bugle Building and
/// Item Shopkeep (menace), Oteclan Landmark (flying, through `first_target_gains_flying`), Sylvan Safekeeper (shroud) and
/// Ajani, Caller of the Pride (flying and double strike) print it.
pub fn first_target_gains_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
    Ok(())
}

/// "It gains [keywords] until end of turn" (CR 611.2a), "it" being the creature the trigger is about (`StackItem::subject`): one
/// layer 6 change for the rest of the turn from the ability's source; an effect on a creature that is no longer the object it was
/// does nothing (CR 400.7). `KEYWORDS` as for `first_target_gains_until_end_of_turn`. Seifer Almasy, Atarka, World Render and
/// Reyav, Master Smith (double strike), Soulblade Corrupter and Seifer, Balamb Rival (deathtouch), Peggy Carter, Secret Agent
/// (indestructible) and Stonehoof Chieftain (trample and indestructible) print it.
pub fn subject_gains_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
    }
    Ok(())
}

/// "`source` gains your choice of [keywords] until end of turn" (CR 608.2d, 611.2a): `target` gains the one the controller
/// picks from `keywords`, labelled by `card`'s `labels` in the same order. Hungering Puppetbeast (trample, hexproof or haste)
/// and Wingnut, Bat on the Belfry (flying, menace or haste) print it.
pub fn gain_your_choice_until_end_of_turn(g: &mut dyn Game, item: &StackItem, card: &'static CardDef, target: ObjectId, keywords: &[Keyword]) -> Result<(), Suspend> {
    let card = g.card_id(card);
    let labels = (0..keywords.len() as u8).map(|option| Label::Card(card, option)).collect();
    let keyword = keywords[crate::choose::one_of(g, item.controller, item.object, labels)? as usize];
    gain_until_end_of_turn(g, item.object, target, keyword);
    Ok(())
}

/// "This creature gains [a keyword] until end of turn" (CR 611.2a): the ability's source gains the keyword for the rest of
/// the turn; an effect on a source that is no longer the object it was does nothing (CR 400.7). Afterthought Sentry, Psychic Frog and Spectacular Spider-Man
/// ("flying"), Fleeting Spirit ("first strike") and Poison Dart Frog ("deathtouch") print it; the named wrappers below are
/// the fn pointers an ability's effect takes.
pub fn this_gains_until_end_of_turn(g: &mut dyn Game, item: &StackItem, keyword: Keyword) -> Result<(), Suspend> {
    gain_until_end_of_turn(g, item.object, item.object, keyword);
    Ok(())
}

/// "This creature gains flying until end of turn" (CR 702.9b): `this_gains_until_end_of_turn` for flying.
pub fn this_gains_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Flying)
}

/// "Target creature gains flying until end of turn" (CR 702.9b, 611.2a): the ability's first target. A target no longer legal gains
/// nothing (CR 608.2b). Helitrooper and Stratosoarer print it.
pub fn first_target_gains_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>(g, item)
}

/// "Target creature loses flying until end of turn" (CR 611.2a, 613.1f): the ability's first target. A target no longer legal loses
/// nothing (CR 608.2b). Adarkar Windform, Radjan Spirit and Canopy Claws print it.
pub fn first_target_loses_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Flying])), Duration::EndOfTurn);
    }
    Ok(())
}

/// "This creature loses [keyword] until end of turn" (CR 611.2a, 613.1f, 400.7): the keywords of `KEYWORDS` leave this creature
/// from its ability as it resolves, until the end of the turn; a creature that has left the battlefield since is a new object,
/// which gets nothing. Tidewater Minion and Torpid Moloch lose defender, Zerapa Minotaur first
/// strike, Ribbon Snake flying and Vintara Elephant trample.
pub fn this_loses_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::LoseKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
    Ok(())
}

/// "Target creature gains first strike until end of turn" (CR 702.7b, 611.2a), as `first_target_gains_flying`. Which targets are
/// allowed is the card's own. Ohran Yeti (a snow creature) and Advance Scout print it.
pub fn first_target_gains_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::FirstStrike]).0 }>(g, item)
}

/// "Target creature gains hexproof until end of turn" (CR 702.11b, 611.2a): the ability's first target. A target no longer legal gains
/// nothing (CR 608.2b). Saru, Unthreatened and Plumecreed Escort print it.
pub fn first_target_gains_hexproof(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof]).0 }>(g, item)
}

/// "This creature gains first strike until end of turn" (CR 702.7a): `this_gains_until_end_of_turn` for first strike.
pub fn this_gains_first_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::FirstStrike)
}

/// "This creature gains deathtouch until end of turn" (CR 702.2b): `this_gains_until_end_of_turn` for deathtouch.
pub fn this_gains_deathtouch(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Deathtouch)
}

/// "This creature gains haste until end of turn" (CR 702.10b): `this_gains_until_end_of_turn` for haste. Thermopod and Goblin
/// Rimerunner ({S}), Skithiryx, the Blight Dragon ({B}) and Thunder Brute print it.
pub fn this_gains_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Haste)
}

/// "This creature gains infect until end of turn" (CR 702.90a): `this_gains_until_end_of_turn` for infect. Pestilent Souleater
/// ({B/P}) and Vector Asp ({B}) print it.
pub fn this_gains_infect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Infect)
}

/// "This creature gains reach until end of turn" (CR 702.17b): `this_gains_until_end_of_turn` for reach. Death-Hood Cobra
/// ({1}{G}) and Moopsy ({2}) print it.
pub fn this_gains_reach(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Reach)
}

/// "This creature gains shroud until end of turn" (CR 702.18a): `this_gains_until_end_of_turn` for shroud. Frost Raptor, Morphling
/// and Giant Crab print it.
pub fn this_gains_shroud(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Shroud)
}

/// "This creature gains indestructible until end of turn" (CR 702.12b): `this_gains_until_end_of_turn` for indestructible.
/// Belligerent Regisaur prints it.
pub fn this_gains_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Indestructible)
}

/// "This creature gains lifelink until end of turn" (CR 702.15b): `this_gains_until_end_of_turn` for lifelink. Cabal Initiate,
/// Cult Healer, Seeker of the Way and Aang, the Last Airbender print it.
pub fn this_gains_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gains_until_end_of_turn(g, item, Keyword::Lifelink)
}

/// "`target` gains hexproof and indestructible until end of turn" (CR 702.11b, 702.12b, 611.2a): both keywords from one
/// effect, a layer 6 change for the rest of the turn. Invasion of Gobakhan's Lightshield Array, Spectacular Spider-Man,
/// Restoration Magic and Defend the Rider print it.
pub fn gain_hexproof_and_indestructible_until_end_of_turn(g: &mut dyn Game, source: ObjectId, target: ObjectId) {
    g.add_effect(source, target, EffectKind::AddKeywords(Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible])), Duration::EndOfTurn);
}

/// "Target permanent gains hexproof and indestructible until end of turn" (CR 702.11b, 702.12b, 611.2a), the permanent being the
/// spell or ability's first target; nothing if it is no longer a legal target as it resolves (CR 608.2b). Concerted Care, Defend the
/// Rider, Restoration Magic, Vigorbloom Charm and Plaza of Heroes print it.
pub fn target_gains_hexproof_and_indestructible_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible]).0 }>(g, item)
}

/// "Target creature gets +`power`/+`toughness` until end of turn. If it's [a quality], it also gains `keywords` until end of turn."
/// (CR 611.2a, 613.1f): two sentences, the creature being the spell's first target; `quality` is asked of it as the second is followed
/// (CR 608.2c). Nothing if it is no longer a legal target as the spell resolves (CR 608.2b). Gimli's Fury and Blessing of Belzenlok
/// (legendary), Built to Last and Built to Smash (an artifact creature) and Karametra's Blessing (enchanted or an enchantment) print it.
pub fn target_creature_gets_then_gains_if(
    g: &mut dyn Game,
    item: &StackItem,
    (power, toughness): (i32, i32),
    quality: fn(&dyn Query, ObjectId) -> bool,
    keywords: &[Keyword],
) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    crate::pump(g, item.object, creature, power, toughness);
    g.end_sentence();
    if quality(g, creature) {
        g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords::of(keywords)), Duration::EndOfTurn);
    }
    Ok(())
}

/// "A creature or planeswalker with the greatest mana value among creatures and planeswalkers they control": the
/// permanents `player` controls now that tie for the greatest mana value (`Query::mana_value`: tokens, copies and face-down
/// permanents read as the rules say) in the one group of their creatures and planeswalkers, so a planeswalker of 5 outranks a
/// creature of 3. The player chooses among them (CR 701.21a, 608.2d). Break Under Pressure sacrifices one of them; End of
/// the Hunt exiles one; `each_opponent_sacrifices_a_greatest_creature_or_planeswalker` asks it of each opponent's
/// permanents.
pub fn greatest_mana_value_creature_or_planeswalker(q: &dyn Query, player: PlayerId) -> Vec<ObjectId> {
    let group: Vec<ObjectId> = q
        .permanents_of(player)
        .into_iter()
        .filter(|&id| {
            let chars = q.chars(id);
            chars.is(CardType::Creature) || chars.is(CardType::Planeswalker)
        })
        .collect();
    let greatest = group.iter().map(|&id| q.mana_value(id)).max().unwrap_or(0);
    group.into_iter().filter(|&id| q.mana_value(id) == greatest).collect()
}

/// "Each opponent sacrifices a creature or planeswalker with the greatest mana value among creatures and planeswalkers they
/// control" as a spell's whole effect (CR 101.4, 701.21a, 101.2): `each_opponent_sacrifices` does the turn order, each opponent's
/// choice among their own permanents tied for the greatest (`greatest_mana_value_creature_or_planeswalker`, judged before anything is
/// sacrificed) and the one sacrifice of all the choices. Flare of Malice and Soul Shatter print it.
pub fn each_opponent_sacrifices_a_greatest_creature_or_planeswalker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::each_opponent_sacrifices(g, item.controller, item.object, 1, |q, id| {
        greatest_mana_value_creature_or_planeswalker(q, q.controller(id)).contains(&id)
    })
}

/// "Exile each opponent's graveyard" (CR 406.2, 608.2f): every card in the graveyard of each opponent of `controller` still in
/// the game (CR 800.4a), in one move. Soul-Guide Lantern and Dauntless Scrapbot print it.
pub fn exile_each_opponents_graveyard(g: &mut dyn Game, controller: PlayerId) {
    let mut cards = Vec::new();
    for opponent in g.state().opponents(controller).collect::<Vec<_>>() {
        cards.extend(g.state().graveyard_cards(opponent));
    }
    g.exile_all(&cards);
}

/// "Exile each opponent's graveyard" or "exile all opponents' graveyards" as a resolving spell's or ability's whole effect:
/// `exile_each_opponents_graveyard` for its controller. Soul-Guide Lantern and Kaya's Guile print it.
pub fn exile_all_opponents_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    exile_each_opponents_graveyard(g, item.controller);
    Ok(())
}

/// "For each [permanent] exiled this way, its controller draws a card" (CR 608.2h, 121.2c), after `exiled`, what
/// `Game::exile_all` of `permanents` returned: in turn order each player draws for those they last controlled that did reach
/// exile, tokens too. King Solomon's Frogs and Martyr's Cry print it.
pub fn each_ones_controller_draws(g: &mut dyn Game, permanents: &[ObjectId], exiled: &[ObjectId]) {
    for player in g.state().apnap().collect::<Vec<_>>() {
        let count = permanents.iter().filter(|&&p| g.obj(p).became.is_some_and(|b| exiled.contains(&b)) && g.controller(p) == player).count();
        g.draw(player, count as u32);
    }
}

/// "Gain control of [permanents] until end of turn. Untap them. They gain haste until end of turn." (CR 613.1b, 611.2a, 611.2c,
/// 702.10): `permanents`, fixed as `item` begins this, change hands at once (CR 603.2c), untap together, and each gains haste.
/// Three sentences, so state triggers are judged between them (CR 603.8, 608.2c). One already untapped, or already its
/// controller's, gets the rest all the same. Broadcast Takeover, Call for Aid, In the Darkness Bind
/// Them and Mutinous Massacre print it; `gain_control_untap_and_haste_of_targets_until_end_of_turn` is it for a spell's targets.
pub fn gain_control_untap_and_haste_until_end_of_turn(g: &mut dyn Game, item: &StackItem, permanents: &[ObjectId]) {
    g.gain_control_of_all(item.object, permanents, item.controller, Duration::EndOfTurn);
    g.end_sentence();
    g.untap_together(permanents);
    g.end_sentence();
    each_gains_haste_until_end_of_turn(g, item, permanents);
}

/// `gain_control_untap_and_haste_until_end_of_turn` for every target of `item` still legal as it begins to resolve (CR 608.2b), as a whole
/// effect. Harness by Force (any number of target creatures) and Mass Mutiny (a slot for each opponent) print it.
pub fn gain_control_untap_and_haste_of_targets_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let permanents = crate::targets::legal_objects(g, item);
    gain_control_untap_and_haste_until_end_of_turn(g, item, &permanents);
    Ok(())
}

/// "The total number of creatures those players control" / "creatures those opponents control" (CR 608.2b, 608.2h): the
/// creatures of every player `item` targets who is still a legal target, counted as this is asked. Call the Coppercoats and
/// Officious Interrogation print it.
pub fn creatures_target_players_control(g: &dyn Game, item: &StackItem) -> usize {
    crate::targets::legal_players(g, item).into_iter().map(|player| crate::creatures_you_control(g, player)).sum()
}

/// "Exile target player's graveyard" (CR 406.2, 701.13): every card in the graveyard of the ability's first target player in
/// one move; nothing if that player is no longer a legal target (CR 608.2b). The pile is linked to the ability's source
/// (CR 607.2a), for a linked ability that reads it ("a creature card exiled with it"); nothing returns it (CR 610.3 does not
/// apply). Kutzil's Flanker and Tormod's Crypt print it, Assimilation Assessor with its linked trigger.
pub fn exile_first_target_players_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        let cards: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
        g.exile_with(&cards, g.linked(item), false);
    }
    Ok(())
}

/// "Exile target player's graveyard. Put a +1/+1 counter on this creature for each creature card exiled this way" (CR 701.13a, 122.1a,
/// 608.2c): the whole graveyard of the first target player is exiled together, and the creature cards among what was exiled are
/// counted. Malanthrope prints it, and Grey Host Reinforcements in other words ("a number of +1/+1 counters equal to").
pub fn exile_first_target_players_graveyard_then_grow_per_creature_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let cards: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let exiled = g.exile_all(&cards);
    g.end_sentence();
    let creatures = exiled.iter().filter(|&&card| g.chars(card).is(CardType::Creature)).count();
    g.add_counters(item.object, CounterKind::PlusOne, creatures as i32);
    Ok(())
}

/// "Exile any number of target players' graveyards" (CR 406.2, 608.2b): every card in the graveyard of each of the ability's
/// target players still legal, in one move. With no targets, or none still legal, nothing happens. The Death of Gwen
/// Stacy's chapter III and Stonespeaker Crystal print it.
pub fn exile_target_players_graveyards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards: Vec<ObjectId> = crate::targets::legal_players(g, item)
        .into_iter()
        .flat_map(|player| g.state().graveyard_cards(player).collect::<Vec<_>>())
        .collect();
    g.exile_all(&cards);
    Ok(())
}

/// "All [color] creatures" for a one-shot effect (CR 608.2c): the creatures on the battlefield that are `color`, whoever controls
/// them, the color read through the words of the source's text (CR 612.2). Cleanse destroys the black ones, Major Teroh
/// exiles them, and Martyr's Cry exiles the white ones.
pub fn creatures_on_the_battlefield_of_color(g: &dyn Game, source: ObjectId, color: Color) -> Vec<ObjectId> {
    let color = g.words(source).color(color);
    creatures_on_the_battlefield(g).into_iter().filter(|&id| g.chars(id).colors.has(color)).collect()
}

/// "Exile all creatures" (CR 406.2, 608.2f): every creature on the battlefield, whoever controls it, in one move, tokens too.
/// How many were exiled (CR 608.2c: the moves made, those a replacement sent elsewhere included; a merged creature once
/// however many cards it became, CR 731.2, 731.3c), for "X is the number of creatures exiled this way". Sunfall and
/// Overwrite the Multiverse print it.
pub fn exile_all_creatures(g: &mut dyn Game) -> usize {
    let creatures: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    let exiled = g.exile_all(&creatures);
    g.permanents_left(&exiled).len()
}

/// "Exile all graveyards" (CR 406.2): every card in every graveyard, each to its owner's exile zone, in one move (CR 608.2c).
/// Rest in Peace and Farewell print it.
pub fn exile_all_graveyards(g: &mut dyn Game) {
    let mut cards: Vec<ObjectId> = Vec::new();
    for owner in g.state().seats() {
        cards.extend(g.state().graveyard_cards(owner));
    }
    g.exile_all(&cards);
}

/// "Target player exiles a card from their graveyard" (CR 608.2b, 608.2d, 701.13a): the first target, if still legal, chooses
/// exactly one card of their own graveyard as the ability resolves - the chooser is that player, not the controller - and it is
/// exiled; with an empty graveyard nothing is. Merrow Bonegnawer and Relic of Progenitus print it.
pub fn target_player_exiles_a_card_from_their_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let graveyard = g.state().graveyard_cards(player).collect();
    let chosen = crate::choose::select(g, player, item.object, Purpose::Exile, graveyard, crate::select::cards(crate::select::exactly(1)))?;
    g.exile_all(&chosen);
    Ok(())
}

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn." (CR 613.1b,
/// 611.2a, 702.10): the resolving spell's first target, if it is still legal (CR 608.2b), which it returns. Act of Treason
/// and Vengeful Possession print it (Threaten untaps first: `untap_gain_control_and_haste`); one the caster already controls is
/// untapped and given haste all the same (Act of Treason's ruling).
pub fn gain_control_untap_haste(g: &mut dyn Game, item: &StackItem) -> Option<ObjectId> {
    gain_control_untap_haste_for(g, item, Duration::EndOfTurn)
}

/// [`gain_control_untap_haste`] as a whole effect, for a card whose text ends there (CR 611.2a, 613.1b): Act of Treason and
/// Claim the Firstborn print it of a creature, Infernal Captor of an artifact or creature.
pub fn gain_control_untap_haste_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_control_untap_haste(g, item);
    Ok(())
}

/// "Gain control of target [permanent] ... Untap it.", the first two sentences of a text whose next one gives it more than haste alone
/// (CR 613.1b, 611.2a, 701.26b): the first target, if it is still legal (CR 608.2b), taken for `duration`, then untapped. It returns the
/// permanent for the sentences after it, which must not ask for the target again: legality is judged once, as the resolution
/// begins (CR 608.2b), and a permanent that now has its new controller's protection or shroud is the same "it" (CR 608.2c). Ends the
/// second sentence too. Furnace Reins, Invoke the Winds and Momo's Heist print it.
pub fn gain_control_and_untap(g: &mut dyn Game, item: &StackItem, duration: Duration) -> Option<ObjectId> {
    let it = crate::targets::object(g, item, 0)?;
    g.gain_control(item.object, it, item.controller, duration);
    g.end_sentence();
    g.untap(it);
    g.end_sentence();
    Some(it)
}

/// "Gain control of target creature until end of turn. Untap it. It gains [keyword] and haste until end of turn." (CR 611.2a, 702.10):
/// `gain_control_and_untap`, then `KEYWORDS`, haste among them, by one effect, as the one sentence says. Lose Calm and The Beast,
/// Deathless Prince (menace and haste) and Traitorous Blood (trample and haste) print it.
pub fn gain_control_untap_and_give_keywords_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = gain_control_and_untap(g, item, Duration::EndOfTurn) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
    Ok(())
}

/// "Gain control of target creature until end of turn. Untap that creature. It gets +N/+0 and gains haste until end of turn." (CR
/// 611.2a, 613.4c, 702.10): `gain_control_and_untap`, then the pump and the haste in one instruction, as the one sentence says.
/// Unwilling Recruit prints it with X; `gain_control_untap_pump_and_haste_until_end_of_turn` is the fixed number's.
pub fn gain_control_untap_pump_and_haste(g: &mut dyn Game, item: &StackItem, power: i32) {
    let Some(creature) = gain_control_and_untap(g, item, Duration::EndOfTurn) else { return };
    instruction(g, |g| {
        crate::pump(g, item.object, creature, power, 0);
        crate::haste_until_end_of_turn(g, item.object, creature);
    });
}

/// `gain_control_untap_pump_and_haste` with a printed number, as a whole effect: Malevolent Whispers, Mascot Interception and
/// Traitorous Instinct print it with +2/+0.
pub fn gain_control_untap_pump_and_haste_until_end_of_turn<const POWER: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_control_untap_pump_and_haste(g, item, POWER);
    Ok(())
}

/// "Untap target [permanent] and gain control of it until end of turn. It gains haste until end of turn." (CR 608.2c, 611.2a, 702.10):
/// the first target, if it is still legal (CR 608.2b), untapped first, while its old controller still controls it, and taken in the same
/// instruction, then given haste. It returns the permanent, for the sentences after it. Flash Conscription prints it, and
/// `untap_gain_control_and_haste_until_end_of_turn` is the cards' whose text ends there.
pub fn untap_gain_control_and_haste(g: &mut dyn Game, item: &StackItem) -> Option<ObjectId> {
    let it = crate::targets::object(g, item, 0)?;
    instruction(g, |g| {
        g.untap(it);
        g.gain_control(item.object, it, item.controller, Duration::EndOfTurn);
    });
    g.end_sentence();
    crate::haste_until_end_of_turn(g, item.object, it);
    Some(it)
}

/// `untap_gain_control_and_haste` as a whole effect: Temporary Insanity, Threaten and Word of Seizing print it.
pub fn untap_gain_control_and_haste_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap_gain_control_and_haste(g, item);
    Ok(())
}

/// `gain_control_untap_haste` with the control lasting `duration`: Evil's Thrall's control lasts until the end of its controller's
/// next turn when they control a Villain of greater mana value; the haste lasts until end of turn all the same.
pub fn gain_control_untap_haste_for(g: &mut dyn Game, item: &StackItem, duration: Duration) -> Option<ObjectId> {
    let creature = crate::targets::object(g, item, 0)?;
    gain_control_of_untap_haste(g, item, creature, duration);
    Some(creature)
}

/// `gain_control_untap_haste_for` of a creature the ability names some other way than by targeting it: The Wrath of Khan's
/// delayed ability, about the creature its chapter I dealt damage to (CR 603.7c). A creature that has left the battlefield
/// is a new object none of the three instructions reaches (CR 400.7).
pub fn gain_control_of_untap_haste(g: &mut dyn Game, item: &StackItem, creature: ObjectId, duration: Duration) {
    g.gain_control(item.object, creature, item.controller, duration);
    // Three sentences, each judged by the state triggers before the next (CR 603.8, 608.2c).
    g.end_sentence();
    g.untap(creature);
    g.end_sentence();
    crate::haste_until_end_of_turn(g, item.object, creature);
}

/// "Gain control of target creature until end of turn. Untap it. It gains haste and [an ability] until end of turn." (CR 611.2a, 613.1f):
/// `gain_control_and_untap`, then the haste and the card's `delayed` ability number `GRANTED` in one instruction, as the one sentence
/// says. Firbolg Flutist (myriad) and Shackles of Treachery (a quoted ability) print it.
pub fn gain_control_untap_haste_and_grant_until_end_of_turn<const GRANTED: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = gain_control_and_untap(g, item, Duration::EndOfTurn) else { return Ok(()) };
    let granted = AbilityRef::delayed(item.ability.card, GRANTED);
    instruction(g, |g| {
        crate::haste_until_end_of_turn(g, item.object, creature);
        g.add_effect(item.object, creature, EffectKind::AddAbility(granted), Duration::EndOfTurn);
    });
    Ok(())
}

/// "Those creatures gain haste until end of turn" (CR 611.2c, 702.10): one instruction, so one effect on them all. Reins of Power
/// and Twist Allegiance print it after `you_and_opponent_swap_creatures_until_end_of_turn`.
pub fn each_gains_haste_until_end_of_turn(g: &mut dyn Game, item: &StackItem, permanents: &[ObjectId]) {
    instruction(g, |g| {
        for &permanent in permanents {
            crate::haste_until_end_of_turn(g, item.object, permanent);
        }
    });
}

/// "Gain control of target creature until end of turn. Untap that creature. Until end of turn, it gains haste and becomes a [creature
/// type] in addition to its other types." (CR 611.2a, 613.1d, 702.10): `gain_control_and_untap`, then the haste and the added type
/// `TYPE` (`lands::sub(..)`) in one instruction, as the one sentence says, the type read through the words of the source's text (CR
/// 612.2). Coercive Recruiter (Pirate) and Loki's Scepter (Villain) print it.
pub fn gain_control_untap_haste_and_add_type_until_end_of_turn<const TYPE: u16>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = gain_control_and_untap(g, item, Duration::EndOfTurn) else { return Ok(()) };
    let added = crate::lands::word(g, item.object, TYPE);
    instruction(g, |g| {
        g.add_effect(item.object, creature, EffectKind::AddSubtype(added), Duration::EndOfTurn);
        crate::haste_until_end_of_turn(g, item.object, creature);
    });
    Ok(())
}

/// "You and [`opponent`] each gain control of all creatures the other controls until end of turn" (CR 611.2c, 613.1b): the creatures
/// each controls as this begins, all changing hands in one action (CR 603.2c), so neither player's half sees the other's done. It
/// is no exchange (CR 701.12): one creature that can't be taken, or a player with none, stops nothing else. The creatures, for the
/// sentences after it. Reins of Power and Twist Allegiance print it.
pub fn you_and_opponent_swap_creatures_until_end_of_turn(g: &mut dyn Game, item: &StackItem, opponent: PlayerId) -> Vec<ObjectId> {
    let you = item.controller;
    let taken: Vec<(ObjectId, PlayerId)> = creatures_on_the_battlefield(g)
        .into_iter()
        .filter_map(|creature| match g.controller(creature) {
            player if player == you => Some((creature, opponent)),
            player if player == opponent => Some((creature, you)),
            _ => None,
        })
        .collect();
    instruction(g, |g| {
        g.settle_once(&mut |g| {
            for &(creature, player) in &taken {
                g.gain_control(item.object, creature, player, Duration::EndOfTurn);
            }
        });
    });
    taken.into_iter().map(|(creature, _)| creature).collect()
}

/// "Untap target [permanent] an opponent controls and gain control of it until end of turn. It gains haste until end of turn.
/// When you lose control of [it], tap it." (CR 608.2c, 611.2a, 603.7c): the first target, if still legal (CR 608.2b), untapped
/// and taken in one instruction, then given haste, then watched by the card's delayed ability 0 (`triggers::YOU_LOSE_CONTROL_OF_THIS`
/// into `tap_subject`). Ray of Command (a creature) and Magus of the Unseen (an artifact) print it; the target filter is theirs.
pub fn untap_and_borrow_tapping_it_when_lost(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(it) = untap_gain_control_and_haste(g, item) else { return Ok(()) };
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::WhenEvent, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::Object(it));
    Ok(())
}

/// "Tap it" (CR 701.26a): a delayed ability's subject (CR 603.7c). The "when you lose control of [it], tap it" of Ray of Command
/// and Magus of the Unseen (`untap_and_borrow_tapping_it_when_lost`).
/// Enormous Energy Blade's "tap that creature" too: the creature it became attached to, even if it is attached to another by now.
pub fn tap_subject(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(it) = item.subject.object() {
        g.tap(it);
    }
    Ok(())
}

const MAY_TRANSFORM: Question = Question::new("Transform", "transform {source}?", "", "Transform", "Don't transform");

/// "You may transform [this]" (CR 701.27, 608.2d): asked as the ability resolves, and it transforms only if it is still the
/// permanent the ability is of (CR 400.7) and has not transformed since the ability was put onto the stack (CR 701.27g). Poppet
/// Stitcher, Serah Farron and Search for Azcanta print it.
pub fn may_transform_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if ask_may(g, item.controller, item.object, Purpose::Ask(&MAY_TRANSFORM))? {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "You may transform [this]. If you do, ..." once the player has said yes: whether they did (CR 118.12, 608.2d). They can't if it is no
/// longer the permanent the ability is of (CR 400.7), is no double-faced card (CR 701.27d) or has transformed since the ability was put
/// onto the stack (CR 701.27g), and then nothing after "if you do" happens. Aang, Master of Elements and Soul Seizer print it.
pub fn did_transform_self(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let before = g.obj(item.object).transformed;
    g.transform_by(item.object, item)?;
    Ok(g.obj(item.object).transformed != before)
}

const TRANSFORM: Question = Question::new("Transform", "pay {cost} to transform {subject}?", "", "Pay {cost}", "Don't transform");

/// "You may pay [cost]. If you do, transform [this]." Asked as the ability resolves, wherever the permanent is: paying is
/// the choice, and it transforms only if it is still the permanent the ability is of and it hasn't transformed since the
/// ability was put onto the stack (CR 701.27g). The mana paid is no spell's, so mana for spells can't pay it (CR 106.6).
/// Ashling, Rekindled and Sygg, Wanderwine Wisdom print it.
pub fn may_pay_to_transform(g: &mut dyn Game, item: &StackItem, cost: ManaCost) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, of_mana(cost), &TRANSFORM)? {
        g.transform_by(item.object, item)?;
    }
    Ok(())
}

/// "Until end of turn, target creature loses all abilities and becomes a [color] [creature type] with base power and
/// toughness [P]/[T]" (Turn to Frog, Turn // Burn's Turn), for the target in `slot`: continuous effects from a resolved
/// spell (CR 611.2), each in its layer and all at this spell's timestamp (CR 613.7a) - layer 4, its creature types replaced
/// by the one named, its card types and supertypes kept (CR 205.1a, the rulings: an artifact creature stays one); layer 5,
/// that color and no other (CR 105.3); layer 6, every ability it has by then lost, and one gained later kept (CR 613.7, the
/// rulings); layer 7b, the base power and toughness, over every earlier base-setting effect and under a later one, and
/// under whatever modifies them, counters included (layer 7c). Abilities that already triggered or were activated still
/// resolve (the rulings). It lasts until the cleanup step (CR 514.2). The color and the creature type are words of the
/// spell's text (CR 612), read through its words. With the target gone or no longer a creature, nothing happens (CR 608.2b).
pub fn loses_all_abilities_and_becomes(g: &mut dyn Game, item: &StackItem, slot: usize, color: Color, kind: Subtype, power: i32, toughness: i32) {
    let Some(creature) = crate::targets::object(g, item, slot) else { return };
    each_loses_all_abilities_and_becomes(g, item, &[creature], color, kind, power, toughness);
}

/// The same for every creature of a set, all one instruction (CR 608.2c, 611.2c): the set is what the caller read as the
/// effect resolved. Polymorphist's Jest ("each creature target player controls") prints it of a set.
pub fn each_loses_all_abilities_and_becomes(g: &mut dyn Game, item: &StackItem, creatures: &[ObjectId], color: Color, kind: Subtype, power: i32, toughness: i32) {
    let words = g.words(item.object);
    let source = item.object;
    // One instruction (CR 608.2c): the state triggers see it all done.
    instruction(g, |g| {
        for &creature in creatures {
            g.add_effect(source, creature, EffectKind::LoseAllAbilities, Duration::EndOfTurn);
            g.add_effect(source, creature, EffectKind::SetCreatureType(words.subtype(kind)), Duration::EndOfTurn);
            g.add_effect(source, creature, EffectKind::SetColors(words.colors(ColorSet::of(color))), Duration::EndOfTurn);
            g.add_effect(source, creature, EffectKind::SetPt(power, toughness), Duration::EndOfTurn);
        }
    });
}

/// "Until end of turn, [creatures] become [colors] [creature type]s with base power and toughness [P]/[T]", their abilities kept:
/// continuous effects from a resolved spell (CR 611.2a), each in its layer and all at one timestamp (CR 613.7a) - layer 4, their
/// creature types replaced by the one named and nothing else (CR 205.1a); layer 5, those colors and no other (CR 105.3); layer 7b, the
/// base power and toughness (CR 613.4b), so counters and pumps count on top. The colors and the creature type are words of the
/// spell's text (CR 612.2), read through its words. Startling Development (a blue Serpent, 4/4), Metamorphic Blast (a white Rabbit,
/// 0/1), Fractalize (a green and blue Fractal) and Scale Up (green Wurms, 6/4) print it.
pub fn become_until_end_of_turn(g: &mut dyn Game, item: &StackItem, creatures: &[ObjectId], colors: ColorSet, kind: Subtype, power: i32, toughness: i32) {
    let words = g.words(item.object);
    instruction(g, |g| {
        for &creature in creatures {
            g.add_effect(item.object, creature, EffectKind::SetCreatureType(words.subtype(kind)), Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::SetColors(words.colors(colors)), Duration::EndOfTurn);
            g.add_effect(item.object, creature, EffectKind::SetPt(power, toughness), Duration::EndOfTurn);
        }
    });
}

/// "[Target creature or artifact] loses all abilities and becomes a [color] [creature type] creature with base power and
/// toughness [P]/[T]", for good (CR 611.2a, the rulings: the effect doesn't end at end of turn), for the target in `slot`:
/// one continuous effect from a resolved ability (CR 611.2, 613.6) - one instruction, so one effect at one timestamp (CR
/// 613.7b) - layer 4, its card types replaced by creature (the types it had and the subtypes of those going with them, CR
/// 205.1a; its supertypes kept, the ruling) and its creature types replaced by the one named, so an artifact becomes only a
/// creature of that type and a creature is that type alone; layer 5, that color and no other (CR 105.3); layer 6, every
/// ability it has by then lost, and one gained later kept; layer 7b, the base power and toughness. An effect that depends on
/// it in layer 4 - Arcane Adaptation's, on what it makes a creature (CR 613.8a) - applies after all of it (CR 613.8b), and
/// the creature type it gives is kept. The color and the creature type are words of the ability's text (CR 612), read through its words. With the
/// target gone or no longer a legal target, nothing happens (CR 608.2b). Oko, Thief of Crowns (a green Elk, 3/3) and Lizard,
/// Connors's Curse (a green Lizard, 4/4) print it.
pub fn loses_all_abilities_and_becomes_a_creature_for_good(
    g: &mut dyn Game,
    item: &StackItem,
    slot: usize,
    color: Color,
    kind: Subtype,
    power: i32,
    toughness: i32,
) {
    let Some(target) = crate::targets::object(g, item, slot) else { return };
    loses_all_abilities_and_becomes_a_creature(g, item, target, color, kind, power, toughness, Duration::Indefinite);
}

/// `loses_all_abilities_and_becomes_a_creature_for_good` until end of turn (CR 514.2), for the target in `slot`: "Until end of
/// turn, target nonland permanent loses all abilities and becomes your choice of a blue Frog creature ... or a blue Octopus
/// creature ..." (Mercurial Transformation, which chooses as it resolves).
pub fn loses_all_abilities_and_becomes_a_creature_until_end_of_turn(
    g: &mut dyn Game,
    item: &StackItem,
    slot: usize,
    color: Color,
    kind: Subtype,
    power: i32,
    toughness: i32,
) {
    let Some(target) = crate::targets::object(g, item, slot) else { return };
    loses_all_abilities_and_becomes_a_creature(g, item, target, color, kind, power, toughness, Duration::EndOfTurn);
}

fn loses_all_abilities_and_becomes_a_creature(
    g: &mut dyn Game,
    item: &StackItem,
    target: ObjectId,
    color: Color,
    kind: Subtype,
    power: i32,
    toughness: i32,
    duration: Duration,
) {
    let source = item.object;
    let words = g.words(source);
    // One instruction (CR 608.2c): the state triggers see it all done.
    instruction(g, |g| {
        g.add_effect(source, target, EffectKind::LoseAllAbilities, duration);
        g.add_effect(source, target, EffectKind::SetTypes(TypeSet::of(&[CardType::Creature])), duration);
        g.add_effect(source, target, EffectKind::LoseAllCreatureTypes, duration);
        g.add_effect(source, target, EffectKind::AddSubtype(words.subtype(kind)), duration);
        g.add_effect(source, target, EffectKind::SetColors(words.colors(ColorSet::of(color))), duration);
        g.add_effect(source, target, EffectKind::SetPt(power, toughness), duration);
    });
}

/// The creature a permanent becomes in "it becomes a [P/T] [creature types] creature [with keywords] [and an ability]"
/// (`becomes_creature_for_good`, `becomes_creature_in_addition`): the creature types as the text prints them, read through the
/// permanent's words as it is made (CR 612).
#[derive(Clone, Copy)]
pub struct CreatureForm<'a> {
    pub power: i32,
    pub toughness: i32,
    pub subtypes: &'a [Subtype],
    pub keywords: Keywords,
    /// The ability the text gives it in quotation marks (Veiled Apparition), if any.
    pub ability: Option<AbilityRef>,
}

impl<'a> CreatureForm<'a> {
    /// "a [power]/[toughness] [subtypes] creature".
    pub const fn new(power: i32, toughness: i32, subtypes: &'a [Subtype]) -> Self {
        Self { power, toughness, subtypes, keywords: Keywords::NONE, ability: None }
    }

    /// "... with [keywords]".
    pub const fn with(self, keywords: &[Keyword]) -> Self {
        Self { keywords: Keywords::of(keywords), ..self }
    }

    /// "... with "[ability]"".
    pub const fn with_ability(self, ability: AbilityRef) -> Self {
        Self { ability: Some(ability), ..self }
    }
}

/// "This enchantment becomes a [P/T] [creature types] creature [with keywords] in addition to its other types" and "... It's still an
/// enchantment" (CR 205.1b, 613.1d), for `duration`: `animate`, which keeps every type it had. Still Life, Halcyon Glaze, Riddleform,
/// Testament of Faith, Reptilian Reflection, Cacophony Unleashed, Daxos's Torment and Reverberating Summons print it until end of turn.
pub fn becomes_creature_in_addition(g: &mut dyn Game, item: &StackItem, form: &CreatureForm, duration: Duration) -> Result<(), Suspend> {
    let words = g.words(item.object);
    let subtypes: Vec<Subtype> = form.subtypes.iter().map(|&subtype| words.subtype(subtype)).collect();
    let animation = crate::Animation {
        power: form.power,
        toughness: form.toughness,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &subtypes,
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: form.keywords,
        ability: form.ability,
    };
    crate::animate(g, item.object, item.object, &animation, duration);
    Ok(())
}

/// "It becomes a [P/T] [creature types] creature [with keywords] [and an ability]", with no "in addition" and no duration (CR
/// 205.1a, 611.2a): Creature replaces the card types it had, the creature types it had give way to the ones named, and nothing ends
/// it but another effect. Its name, colors, supertypes, abilities, counters and whatever is attached to it stay. One instruction (CR
/// 608.2c), so one timestamp. The Hidden, Opal and Veiled enchantments of Urza's block print it, each "if this permanent is an
/// enchantment" (`this_is_an_enchantment`), and Lurking Evil as an activated ability.
pub fn becomes_creature_for_good(g: &mut dyn Game, item: &StackItem, form: &CreatureForm) -> Result<(), Suspend> {
    becomes_creature_with_protection(g, item, form, ColorSet(0));
    Ok(())
}

/// The one instruction of `becomes_creature_for_good` and `this_becomes_only_a_creature`, `protection` the colors it has protection
/// from as well. Nothing if the permanent has left the battlefield (CR 400.7).
fn becomes_creature_with_protection(g: &mut dyn Game, item: &StackItem, form: &CreatureForm, protection: ColorSet) {
    let me = item.object;
    if !crate::targets::permanent(g, me) {
        return;
    }
    let words = g.words(me);
    instruction(g, |g| {
        g.add_effect(me, me, EffectKind::SetTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
        g.add_effect(me, me, EffectKind::LoseAllCreatureTypes, Duration::Indefinite);
        for &subtype in form.subtypes {
            g.add_effect(me, me, EffectKind::AddSubtype(words.subtype(subtype)), Duration::Indefinite);
        }
        g.add_effect(me, me, EffectKind::AddKeywords(form.keywords), Duration::Indefinite);
        g.add_effect(me, me, EffectKind::Protection(protection), Duration::Indefinite);
        if let Some(ability) = form.ability {
            g.add_effect(me, me, EffectKind::AddAbility(ability), Duration::Indefinite);
        }
        g.add_effect(me, me, EffectKind::SetPt(form.power, form.toughness), Duration::Indefinite);
    });
}

/// "Until end of turn, [these permanents] become 4/4 red Dragon creatures" with `keywords`, and nothing about being "still" what they
/// were (CR 205.1a, 611.2a, 613.1d-f): Creature replaces their card types, so a planeswalker is none until the turn ends, its
/// planeswalker types go with the type, their creature types give way to Dragon, and red replaces their colors; names, supertypes,
/// abilities and counters stay, so loyalty abilities can still be activated and damage removes no loyalty. "Dragon" and "red" are read
/// through the source's words (CR 612.2). One instruction. Sarkhan, the Dragonspeaker and Sarkhan the Masterless print it.
pub fn become_only_red_dragon_creatures_4_4_until_end_of_turn(g: &mut dyn Game, item: &StackItem, permanents: &[ObjectId], keywords: Keywords) {
    let words = g.words(item.object);
    let colors = ColorSet::of(words.color(Color::Red));
    let dragon = words.subtype(Subtype::Dragon);
    instruction(g, |g| {
        for &permanent in permanents {
            for kind in [
                EffectKind::SetTypes(TypeSet::of(&[CardType::Creature])),
                EffectKind::LoseAllCreatureTypes,
                EffectKind::AddSubtype(dragon),
                EffectKind::SetColors(colors),
                EffectKind::AddKeywords(keywords),
                EffectKind::SetPt(4, 4),
            ] {
                g.add_effect(item.object, permanent, kind, Duration::EndOfTurn);
            }
        }
    });
}

/// "This permanent becomes an enchantment" (CR 205.1a, 611.2a): for good, Enchantment replaces the card types it had, and its creature
/// types go with Creature. The power, toughness and keywords given to the creature it was stay under it, unused while it isn't one.
/// Opal Acrolith and Hidden Stag print it.
pub fn becomes_an_enchantment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::SetTypes(TypeSet::of(&[CardType::Enchantment])), Duration::Indefinite);
    Ok(())
}

/// A Gideon's "Until end of turn, Gideon becomes a P/T [colors] [creature types] creature [with keywords] that's still a
/// planeswalker. Prevent all damage that would be dealt to him this turn." (CR 205.1b, 611.2a, 613.1d, 615.1): the
/// animation is laid over him until the cleanup step as a manland's is (`animate`: the creature type, the colors where the
/// text names some, the keywords, the base power and toughness), the creature types and colors read through his words (CR
/// 612); then, in its own sentence, all damage that would be dealt to him this turn is prevented, by any source, combat or
/// not. Neither happens to a new object, should he have left (CR 400.7). Gideon, Battle-Forged and Gideon of the Trials
/// (a 4/4 Human Soldier with indestructible), Gideon, Martial Paragon (5/5), Gideon, Ally of Zendikar (a 5/5 Human Soldier
/// Ally), Gideon Jura (a 6/6 Human Soldier, no keyword) and Gideon, the Oathsworn (a 5/5 white Soldier) print it. The card
/// lists `prevention::ANY_DAMAGE` `index`th in its `granted_preventions`.
pub fn planeswalker_becomes_creature_preventing_damage(
    g: &mut dyn Game,
    item: &StackItem,
    (power, toughness): (i32, i32),
    colors: Option<ColorSet>,
    subtypes: &[Subtype],
    keywords: Keywords,
    index: u8,
) {
    let words = g.words(item.object);
    let subtypes: Vec<Subtype> = subtypes.iter().map(|&s| words.subtype(s)).collect();
    let animation = crate::Animation {
        power,
        toughness,
        colors: colors.map(|c| words.colors(c)),
        types: TypeSet::NONE,
        subtypes: &subtypes,
        all_creature_types: false,
        replaces_creature_types: false,
        keywords,
        ability: None,
    };
    crate::animate(g, item.object, item.object, &animation, Duration::EndOfTurn);
    g.end_sentence();
    crate::prevention::this_turn(g, item, Target::Object(item.object), index, Shield::All);
}

/// "Target creature or land you control becomes a 4/4 Elemental creature with haste in addition to its other types until end of turn. It
/// must be blocked this turn if able." (CR 613.1d, 613.4b, 611.2a, 509.1c, 608.2b): the first target, if still legal as this resolves,
/// is animated as a 4/4 Elemental with haste (`animate`: the creature type and the Elemental added, its other types and abilities kept,
/// its colors untouched), then, in its own sentence, the requirement on that object for the turn (a rule of the game, CR 611.2c). The
/// card lists its `MustBeBlocked` rule `0`th in its `lasting_rules`. Vengeant Earth and Elemental Uprising print it. Nothing happens if
/// the target is no longer legal.
pub fn target_becomes_4_4_elemental_with_haste_that_must_be_blocked(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let subtypes = [g.words(item.object).subtype(Subtype::Elemental)];
    let animation = crate::Animation {
        power: 4,
        toughness: 4,
        colors: None,
        types: TypeSet::NONE,
        subtypes: &subtypes,
        all_creature_types: false,
        replaces_creature_types: false,
        keywords: Keywords::of(&[Keyword::Haste]),
        ability: None,
    };
    crate::animate(g, item.object, permanent, &animation, Duration::EndOfTurn);
    g.end_sentence();
    g.add_lasting_rule(item, 0, Target::Object(permanent), Duration::EndOfTurn);
    Ok(())
}

/// "Put `N` -1/-1 counters on target creature" (CR 122.1a, 608.2b), the first target still legal on resolution; nothing when the
/// slot was left empty ("up to one") or the target is gone. Emptiness (three), Bile-Vial Boggart and Nightmare Sower (one) and
/// Blight Rot (four) print it.
pub fn minus_one_counters_on_target<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::MinusOne, N);
    Ok(())
}

/// "You may put a -1/-1 counter on target creature" (CR 603.3d, 608.2d): the target is chosen as the trigger goes on the stack, and
/// its controller chooses whether to put the counter as it resolves. Nothing is asked if the target is no longer legal (CR 608.2b)
/// or can't have the counter put on it (CR 608.2d).
/// Festering Mummy and Necropede print it.
pub fn may_put_a_minus_one_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if can_take_counters(g, creature, CounterKind::MinusOne)
        && ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::MinusOne, 1))?
    {
        g.add_counters(creature, CounterKind::MinusOne, 1);
    }
    Ok(())
}

/// "Put `N` charge counters on target [permanent]" (CR 122.1a, 608.2b): the first target, and nothing if none was chosen or
/// it is no longer legal as this resolves. Drill Too Deep (five) and Seven of Nine, Tertiary Adjunct (two) print it.
pub fn charge_counters_on_target<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(object, CounterKind::Charge, N);
    Ok(())
}

/// "Put a +1/+1 counter on target [permanent]" (CR 122.1a, 608.2b), the first target still legal on resolution.
/// Bristly Bill, Spine Sower, Bow of Nylea, Yoshimaru, Beloved Companion, Kenrith, the Returned King and
/// Gallia, the Merrymaker print it.
pub fn plus_one_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(object) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(object, CounterKind::PlusOne, 1);
    Ok(())
}

/// "You may put a +1/+1 counter on target creature" (CR 608.2d, 122.1a): the choice is made as the ability resolves, and only while
/// the target is still legal (CR 608.2b) and the counter can be put on it. Fungal Behemoth and Oath of the Ancient Wood print it.
pub fn may_put_a_plus_one_counter_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    if can_take_counters(g, creature, CounterKind::PlusOne)
        && ask_may(g, item.controller, item.object, Purpose::PutCounters(CounterKind::PlusOne, 1))?
    {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// "Destroy each nonland permanent with mana value equal to the number of [kind] counters on this [permanent]" (CR 608.2h,
/// 701.8a, 202.3): the counters are those the source has, or had as it last existed when it was sacrificed as a cost; every
/// nonland permanent with that mana value (a token that copies nothing has 0, CR 202.3b) is destroyed together, and a land is
/// none even if it is a creature. `KIND` is the counter's place in `CounterKind::ALL`. Engineered Explosives and Blast Zone
/// (charge) and The Filigree Sylex (oil) print it.
pub fn destroy_each_nonland_permanent_with_mana_value_of_counters<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let counters = g.obj(item.object).counters(CounterKind::ALL[KIND]).max(0) as u32;
    let doomed: Vec<ObjectId> = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| !g.chars(id).is(CardType::Land) && g.mana_value(id) == counters)
        .collect();
    g.destroy_all(&doomed);
    Ok(())
}

/// "Move a +1/+1 counter from this [permanent] onto target [creature]" (CR 122.1: the counter comes off this one and goes onto
/// the target): nothing moves if the target is no longer legal as it resolves (CR 608.2b), and no counter moves if this has
/// none left (CR 400.7). Costume Closet and Explorer's Cache print it.
pub fn move_a_plus_one_counter_from_this_onto_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.move_counters(item.object, creature, CounterKind::PlusOne, 1);
    Ok(())
}

/// "Put a +1/+1 counter on target [creature]. You gain N life." (CR 122.1a, 119.3, 608.2b) as one ability: with its one target
/// illegal as it resolves, neither instruction happens (the core removes the ability as a whole, CR 608.2b). Emergency Medical
/// Hologram and Sunshower Druid print it with one life, Vitu-Ghazi Inspector with two.
pub fn plus_one_counter_on_target_and_you_gain_life<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    plus_one_counter_on_target(g, item)?;
    g.gain_life(item.controller, N);
    Ok(())
}

/// "Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on that creature" (CR 122.1, 701.10e):
/// nothing if the target is no longer legal (CR 608.2b). The count to double is read after the counter is on it, so a creature
/// with none ends with two. Growth Curve and Sazh Katzroy print it.
pub fn plus_one_counter_on_target_then_double(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    crate::double::counters(g, &[creature], CounterKind::PlusOne);
    Ok(())
}

/// "Put a +1/+1 counter on target creature. That creature becomes an artifact in addition to its other types" (CR 122.1a, 205.1b):
/// nothing with no legal target (CR 608.2b). The second sentence states no duration, so the type stays for as long as the creature
/// is that object (CR 611.2a), whatever becomes of the source. Ashnod's Transmogrant and Phyrexian Scriptures' chapter I print it.
pub fn plus_one_counter_on_target_that_becomes_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(creature, CounterKind::PlusOne, 1);
    g.end_sentence();
    g.add_effect(item.object, creature, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact])), Duration::Indefinite);
    Ok(())
}

/// "Put [its / those] counters on [up to one] target [permanent]": as many of each kind as `from` had as it left, read from its
/// last existence on the battlefield (CR 603.10a, 608.2h); the counters are put on, not moved (the rulings), every kind of
/// them, -1/-1 counters too, together as one event (CR 122.6). Nothing if the target is no longer legal (CR 608.2b) or none was
/// chosen. `put_its_counters_on_target` is the ability's own source; Donatello, Mutant Mechanic's is the artifact that died.
pub fn put_counters_of_on_target(g: &mut dyn Game, item: &StackItem, from: ObjectId) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    put_counters_of_on(g, from, target);
    Ok(())
}

/// The counters `from` had as it last existed put on `target`, every kind together as one event (CR 122.6, 603.10a): Donatello,
/// Mutant Mechanic's target and Buzzard-Wasp Colony's own permanent are `target`.
pub fn put_counters_of_on(g: &mut dyn Game, from: ObjectId, target: ObjectId) {
    let puts: Vec<(ObjectId, CounterKind, i32)> = g.obj(from).counter_kinds().map(|(kind, n)| (target, kind, n)).collect();
    g.add_counters_together(&puts);
}

/// "Put its counters on [up to one] target creature" for a trigger about another creature (`Fired::about`, as
/// `triggers::this_or_another_creature_you_control_with_counters_dies` fires): the counters the subject had as it last was, on the first target.
/// Host of the Hereafter and Reluctant Role Model print it.
pub fn put_the_subjects_counters_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(subject) = item.subject else { return Ok(()) };
    put_counters_of_on_target(g, item, subject)
}

/// "When this creature dies [or leaves the battlefield], put its counters on [up to one] target creature" (see `put_counters_of_on_target`). Essence
/// Channeler, Graft Surgeon, Scolding Administrator, Broodguard Elite, Iron Apprentice and Spiteful Squad print it.
pub fn put_its_counters_on_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    put_counters_of_on_target(g, item, item.object)
}

/// "Put a [kind] counter on target creature for each [kind] counter on this creature" of a creature that died or left the
/// battlefield, and "put its [kind] counters on target creature": as many counters of the one kind as it had as it last was
/// there (CR 603.10a, 608.2h), its counters of other kinds staying behind (`put_its_counters_on_target` puts every kind). Nothing
/// if the target is illegal by now (CR 608.2b). `KIND` is a `CounterKind` as `usize`. Servant of the Scale and Selfless Police
/// Captain (+1/+1), Grief Tyrant and Soulstinger (-1/-1, which its controller may do) print it, and modular does it (CR 702.43a).
pub fn put_its_counters_of_kind_on_target<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let n = g.obj(item.object).counters(CounterKind::ALL[KIND]);
    g.add_counters(target, CounterKind::ALL[KIND], n);
    Ok(())
}

/// "Put three +1/+1 counters on target artifact you control. If it isn't a creature, it becomes a 0/0 Robot creature in
/// addition to its other types" (CR 122.1a, 205.1b, 613.1d): the first target, if still legal. The counters always land; the
/// target is made a creature only if it needed to become one, so an artifact creature keeps the power and toughness it had.
/// Does Machines and Donatello, Mutant Mechanic print it.
pub fn three_counters_and_becomes_robot(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    three_counters_and_becomes(g, item, Subtype::Robot)
}

/// "Put three +1/+1 counters on [up to one] target [permanent]. If it isn't a creature, it becomes a 0/0 `kind` creature in
/// addition to its other types" (see `three_counters_and_becomes_robot`, which is the Robot of it). Pizza Face, Gastromancer
/// prints the Mutant.
pub fn three_counters_and_becomes(g: &mut dyn Game, item: &StackItem, kind: Subtype) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.add_counters(target, CounterKind::PlusOne, 3);
    g.end_sentence();
    if !g.chars(target).is(CardType::Creature) {
        let kind = g.words(item.object).subtype(kind);
        instruction(g, |g| {
            g.add_effect(item.object, target, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::Indefinite);
            g.add_effect(item.object, target, EffectKind::AddSubtype(kind), Duration::Indefinite);
            g.add_effect(item.object, target, EffectKind::SetPt(0, 0), Duration::Indefinite);
        });
    }
    Ok(())
}

/// "You may cast [the target card] from your graveyard without paying its mana cost. If that spell would be put into your
/// graveyard, exile it instead." The cast is part of the resolution, ignoring timing (CR 608.2g); an {X} in the cost is 0
/// (CR 107.3b, the rulings). A cast that cannot be completed is given up (CR 734.1). Dreadhorde Arcanist and The Dawning
/// Archaic print it.
pub fn may_cast_first_target_free_exiling_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_cast_first_target(g, item, Some(ManaCost::ZERO), false, ExileInstead::Spell)
}

/// "You may cast [the target card] from your graveyard. If that spell would be put into your graveyard, exile it instead":
/// `may_cast_first_target_free_exiling_it` with its costs paid (CR 601.2f-h), its mana cost or an alternative cost it has, and an
/// {X} chosen as it is cast (the rulings). Chandra, Acolyte of Flame's last ability prints it.
pub fn may_cast_first_target_exiling_it_paying_costs(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    may_cast_first_target(g, item, None, false, ExileInstead::Spell)
}

/// "You may cast target instant or sorcery card from your graveyard this turn. If that spell would be put into your graveyard, exile
/// it instead": a permission to cast the first target (CR 601.3), for its costs - its mana cost or an alternative cost, which this is
/// not (the rulings on Jace: it does not give the card flashback) - with the replacement of its move to the graveyard alone: returned
/// to a hand or put into a library, it goes there (CR 614.1a, `ExileInstead`). Jace, Telepath Unbound and Vohar, Vodalian Desecrator
/// print it.
pub fn may_cast_first_target_this_turn_then_exile(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = crate::targets::object(g, item, 0) {
        g.allow_play(card, item.controller, PlayGrant { expiry: Expiry::EndOfTurn, exile_instead: ExileInstead::Spell, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "Exile target instant or sorcery card from an opponent's graveyard. You may cast it this turn, and mana of any type can be
/// spent to cast that spell. If that spell would be put into a graveyard, exile it instead." The permission is for the card
/// exiled, a new object (CR 400.7), for its own costs and timing; the replacement follows the spell it makes (CR 614.1a), and
/// applies only to its move to the graveyard. Nothing happens once the target is gone (CR 608.2b); a card the exile did not move
/// (a replacement sent it elsewhere) is not castable from where it went. Nita, Forum Conciliator and Dire Fleet Daredevil print it.
pub fn exile_first_target_and_may_cast_it_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    let exiled = g.exile(card);
    g.end_sentence();
    g.allow_play(exiled, item.controller, PlayGrant { expiry: Expiry::EndOfTurn, any_type: true, exile_instead: ExileInstead::Spell, ..PlayGrant::CAST });
    Ok(())
}

/// "Exile [those objects]. For as long as that card remains exiled, its owner may [cast or play] it" (CR 406.2, 400.7, 601.3): they
/// leave together, and each card that reached exile gives `grant` to that card's own owner, whoever controlled it. A merged permanent
/// is every card it became (CR 731.3c); a token is no card (CR 111.7), and a card sent elsewhere instead is not exiled. Release to
/// the Wind, Aerial Extortionist, Extraordinary Journey, Suspend Aggression and Elite Spellbinder print it, each on its own terms.
pub fn exile_and_owners_may_play(g: &mut dyn Game, objects: &[ObjectId], grant: PlayGrant) {
    let exiled = g.exile_all(objects);
    g.end_sentence();
    for card in exiled {
        let (owner, in_exile) = (g.obj(card).owner, g.obj(card).zone.is(ZoneKind::Exile));
        if in_exile && !g.obj(card).token {
            g.allow_play(card, owner, grant);
        }
    }
}

/// "You may cast [the target card]" as the ability resolves, whatever the timing restrictions of its types (CR 608.2g): the
/// first target is cast if its controller says yes, asked about that card by name, and it can be cast; the way is chosen for a card that has several (CR 716.3,
/// 721.3), and a cast that cannot be paid for is given up (CR 734.1). `instead` is the cost paid in place of its own (`None`:
/// its own costs), `any_type` is "mana of any type can be spent to cast that spell" (CR 609.4b), and `exile_instead` the card's own
/// "If that spell would be put into a graveyard, exile it instead" (CR 614.1a) or `ExileInstead::Never`. Tinybones, the
/// Pickpocket (`any_type`) and Quistis Trepe (`any_type`, exiling) print it, besides the two wrappers above.
pub fn may_cast_first_target(g: &mut dyn Game, item: &StackItem, instead: Option<ManaCost>, any_type: bool, exile_instead: ExileInstead) -> Result<(), Suspend> {
    let Some(card) = crate::targets::object(g, item, 0) else { return Ok(()) };
    may_cast_card(g, item, card, instead, any_type, exile_instead)
}

/// "You may cast that card" as the ability resolves: `may_cast_first_target`, for a `card` that is no target of this ability. Power
/// Pack's delayed ability, about a card exiled earlier, prints it.
pub fn may_cast_card(g: &mut dyn Game, item: &StackItem, card: ObjectId, instead: Option<ManaCost>, any_type: bool, exile_instead: ExileInstead) -> Result<(), Suspend> {
    // Judged by its terms: with its costs paid, X announced, a ban some X lifts lets it be begun (CR 601.3a).
    let terms = CastTerms { instead, any_type, exile_instead, ..CastTerms::default() };
    let asked = if instead == Some(ManaCost::ZERO) { Purpose::CastFree } else { Purpose::Cast };
    if g.cast_ways_during_resolution_as(card, terms).is_empty() || !ask_may(g, item.controller, card, asked)? {
        return Ok(());
    }
    let ways = g.cast_ways_during_resolution_as(card, terms);
    let way = crate::choose::cast_way(g, item.controller, card, ways)?.map(|w| w.way);
    g.cast_during_resolution_as(card, CastTerms { way, ..terms })?;
    Ok(())
}

/// "You may cast [the target card] this turn" (CR 601.3): the first target, a card in a graveyard, may be cast by this ability's
/// controller until end of turn. It stays where it is, and its costs and the timing of its types are as usual. Emry, Lurker of
/// the Loch and Zul Ashur, Lich Lord print it.
pub fn may_cast_first_target_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = crate::targets::object(g, item, 0) {
        g.allow_play(card, item.controller, PlayGrant { expiry: Expiry::EndOfTurn, ..PlayGrant::CAST });
    }
    Ok(())
}

/// "When [this creature] dies, you may cast it from your graveyard as an Adventure until the end of your next turn": a
/// permission (CR 601.3) for the card it became in the graveyard (CR 400.7), while it stays there, to cast it as its Adventure
/// only (CR 716.3), paying its costs and at the timing of the Adventure. "Your graveyard": a creature someone else owned went to
/// its owner's (CR 400.3), which is not the ability's controller's, and nothing is granted. Each card of a merged permanent may be
/// cast so (CR 731.3c). Mosswood Dreadknight and Hildibrand Manderville print it.
pub fn may_cast_this_from_your_graveyard_as_an_adventure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    for card in g.found_all_after_move(item.object) {
        if g.obj(card).zone == Zone::graveyard(item.controller) {
            g.allow_play(card, item.controller, PlayGrant { adventure_only: true, expiry: Expiry::EndOfYourNextTurn, ..PlayGrant::CAST });
        }
    }
    Ok(())
}

/// "[This creature] connives" (CR 701.50): the source of the ability connives, even if it has already left the battlefield. Ledger
/// Shredder, M.O.D.O.K., Madame Masque, Norman Osborn and Red Room Recruit print it.
pub fn this_connives(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    crate::connive(g, item.object, item.object)
}

/// "[This creature] connives. When it connives this way, ..." (CR 701.50f, 603.12): `this_connives`, and once that is complete, even
/// if some or all of it was impossible or the creature has left the battlefield, the card's `delayed` ability number 0 triggers as
/// a reflexive ability, its targets chosen as it goes on the stack. Obscura Interceptor and Psychic Pickpocket print it.
pub fn this_connives_then_when_it_does(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_connives(g, item)?;
    g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

/// "Target [creature] connives" (CR 701.50): the first target, if it is still legal (CR 608.2b). Leader, Super-Genius and Villainous
/// Hideout print it.
pub fn target_connives(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    crate::connive(g, creature, item.object)
}

/// "Return the exiled card to its owner's hand" (CR 607.2a): the cards exiled with this ability's object, linked to it. Tidehollow
/// Sculler's second ability, and Champion of the Clachan's and Champions of the Shoal's, whose cost exiled it (CR 607.2q).
pub fn return_exiled_to_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.exiled_with(g.linked(item));
    g.return_to_hand(&exiled);
    Ok(())
}

/// "Target player gains N life" (CR 119.3, 608.2b): the first targeted player gains N life if still legal.
/// Healing Salve, Alabaster Potion and Stream of Life print it with different amounts.
pub fn target_player_gains_life(g: &mut dyn Game, item: &StackItem, n: i32) -> Result<(), Suspend> {
    if let Some(player) = crate::targets::player(g, item, 0) {
        g.gain_life(player, n);
    }
    Ok(())
}

/// "Enchanted/equipped creature gets +P/+T until end of turn" (CR 608.2h, 611.2a): use the attachment as the ability
/// resolves, or as the source last existed, and affect only that same object if it remains on the battlefield.
/// Firebreathing and Umezawa's Jitte print this recipe.
pub fn attached_creature_gets<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to {
        crate::pump(g, item.object, creature, P, T);
    }
    Ok(())
}

/// "Put a +1/+1 counter on equipped creature" (CR 608.2h): the creature this Equipment is attached to as the ability resolves,
/// or as it last existed if the Equipment has left the battlefield; nothing if it is not attached to a creature. Lost Jitte and
/// Tarrian's Soulcleaver print it.
pub fn plus_one_counter_on_equipped_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = g.obj(item.object).attached_to {
        g.add_counters(creature, CounterKind::PlusOne, 1);
    }
    Ok(())
}

/// "This creature can attack this turn as though it didn't have defender" (CR 702.3b, 609.4). Krotiq Nestguard, Vodalian War
/// Machine and Stalked Researcher print it.
pub fn this_can_attack_as_though_it_didnt_have_defender(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::CanAttackDespiteDefender, Duration::EndOfTurn);
    Ok(())
}

/// "This creature gets +P/+T until end of turn" (CR 611.2a). Fallen Angel, Astute Terraformer and Super-Skrull print it.
pub fn pump_self<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    this_gets::<P, T>(g, item)
}

/// "Creatures you control have base power and toughness X/X until end of turn" (CR 613.4b, 611.2c, 107.3a), X the one chosen for
/// the spell or ability: `creatures_you_control_have_base_pt` with it. Biomass Mutation and Katara, Water Tribe's Hope print it.
pub fn creatures_you_control_have_base_pt_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    creatures_you_control_have_base_pt(g, item, item.x as i32);
    Ok(())
}

/// "Creatures you control have base power and toughness `x`/`x` until end of turn" (CR 613.4b, 611.2c): the creatures the
/// controller has as it resolves each get a layer 7b setting effect with `x` as it is then, and no creature that enters later
/// does; counters and pumps still count on top. Biomass Mutation sets the X paid, Jolrael, Mwonvuli Recluse the number of cards
/// in its controller's hand.
pub fn creatures_you_control_have_base_pt(g: &mut dyn Game, item: &StackItem, x: i32) {
    let creatures: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)).collect();
    instruction(g, |g| {
        for id in creatures {
            g.add_effect(item.object, id, EffectKind::SetPt(x, x), Duration::EndOfTurn);
        }
    });
}

/// "Target creature has base power and toughness P/T until end of turn" (CR 613.4b, 611.2a): the first target,
/// if still legal, gets a layer 7b setting effect. Sorceress Queen, Multiply by Zero, Perfected Theory and Quandrix Charm print it.
pub fn set_first_target_base_pt<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = crate::targets::object(g, item, 0) {
        g.add_effect(item.object, creature, EffectKind::SetPt(P, T), Duration::EndOfTurn);
    }
    Ok(())
}

/// "This creature has base power and toughness P/T until end of turn" (CR 613.4b, 611.2a): the ability's source gets a layer 7b
/// setting effect until the cleanup step, so counters and +X/+X still apply on top. Risen Riptide and Stature, Young
/// Avenger print it.
pub fn this_base_pt_until_end_of_turn<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::SetPt(P, T), Duration::EndOfTurn);
    Ok(())
}

/// "This creature has base power and toughness P/T until end of turn and gains [keywords] until end of turn" (CR 613.1f, 613.4b,
/// 611.2a): `this_base_pt_until_end_of_turn` and the abilities in `KEYWORDS` (`Keywords::of(..).0`), one sentence and so one
/// instruction. Battlegate Mimic, Nightsky Mimic, Shorecrasher Mimic and Woodlurker Mimic print it.
pub fn this_base_pt_and_gains_until_end_of_turn<const P: i32, const T: i32, const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        this_base_pt_until_end_of_turn::<P, T>(g, item)?;
        g.add_effect(item.object, item.object, EffectKind::AddKeywords(Keywords(KEYWORDS)), Duration::EndOfTurn);
        Ok(())
    })
}

/// "[For a duration], target noncreature artifact becomes an artifact creature with power and toughness each equal to its mana
/// value" (CR 205.1b, 608.2h, 611.2a): the mana value is read once, as this resolves, and the artifact keeps its other types,
/// colors and abilities. Nothing happens if the first target is no longer legal (CR 608.2b). Xenic Poltergeist (until your next
/// upkeep) and Karn, the Great Creator (until your next turn) print it.
pub fn first_target_becomes_a_creature_the_size_of_its_mana_value(g: &mut dyn Game, item: &StackItem, duration: Duration) {
    let Some(artifact) = crate::targets::object(g, item, 0) else { return };
    let value = g.mana_value(artifact) as i32;
    instruction(g, |g| {
        g.add_effect(item.object, artifact, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), duration);
        g.add_effect(item.object, artifact, EffectKind::SetPt(value, value), duration);
    });
}

/// "This creature isn't a creature until end of turn" (CR 205.1a, 613.1d): the object the ability is of keeps its other types and
/// loses its creature types, power and toughness meanwhile, and is removed from combat if it was attacking or blocking (CR 506.4).
/// Nothing once it has left the battlefield. Weeping Angel and the token of Blink print it.
pub fn this_isnt_a_creature_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if crate::targets::permanent(g, item.object) {
        g.add_effect(item.object, item.object, EffectKind::LoseTypes(TypeSet::of(&[CardType::Creature])), Duration::EndOfTurn);
    }
    Ok(())
}

/// "Until end of turn, target artifact or creature becomes an artifact creature with base power and toughness P/T" (CR 205.1b,
/// 613.1d, 613.4b, 611.2a): the first target, if still legal, gets the artifact and creature types added to what it is (a land stays
/// a land) and a layer 7b setting effect, so counters and pumps count on top and a later setting effect overrides it by timestamp.
/// The two parts are one instruction. Whether there was a target to do it to is returned, for a spell whose later sentences
/// do nothing without one. Mind Transfer Protocol, Behind the Mask and Yotia Declares War print it.
pub fn first_target_becomes_artifact_creature_with_base_pt(g: &mut dyn Game, item: &StackItem, power: i32, toughness: i32) -> bool {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return false };
    instruction(g, |g| {
        g.add_effect(item.object, permanent, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::EndOfTurn);
        g.add_effect(item.object, permanent, EffectKind::SetPt(power, toughness), Duration::EndOfTurn);
    });
    true
}

/// "Target artifact [you control] becomes an artifact creature with base power and toughness P/T" with no duration (CR 611.2a,
/// 205.1b, 613.4b): the first target, if still legal, keeps what it is and is an artifact creature with that base power and
/// toughness until it leaves the battlefield. Tezzeret, Agent of Bolas and Tezzeret the Schemer's emblem print it.
pub fn first_target_becomes_artifact_creature_for_good<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = crate::targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, permanent, EffectKind::AddTypes(TypeSet::of(&[CardType::Artifact, CardType::Creature])), Duration::Indefinite);
        g.add_effect(item.object, permanent, EffectKind::SetPt(P, T), Duration::Indefinite);
    });
    Ok(())
}

/// "[This spell] deals damage to target player equal to the number of cards in that player's hand" (CR 608.2h, 120.3): the hand
/// as it is when this resolves, and no damage at all from an empty one (CR 120.8). Storm Seeker and Runeflare Trap print it.
pub fn damage_target_player_for_cards_in_hand(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    let amount = damage_for_cards_in_hand(g, player);
    g.damage_together(&[(item.object, Target::Player(player), amount)]);
    Ok(())
}

/// Damage equal to the number of cards in a player's hand (CR 608.2h).
/// Storm Seeker and Emberwilde Captain use this amount.
pub fn damage_for_cards_in_hand(q: &dyn Query, player: PlayerId) -> u32 {
    crate::cards_in_hand(q, player) as u32
}

/// Add N colorless mana (CR 106.4). Su-Chi, Konstrari Charm and Ugin, Eye of the Storms use this effect.
pub fn add_colorless<const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::C, N);
    Ok(())
}

/// Add N mana of the kind `M` (`Mana::R as u8`) (CR 106.4): "Add {R}", "Add {R}{R}{R}". Akki Rockspeaker, Chandra, Torch of Defiance,
/// Coal Stoker, Famished Foragers, Priest of Gix, Priest of Urabrask and Burn, Burn, Tree and Fern print it.
pub fn add_mana_of_kind<const M: u8, const N: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::ALL[M as usize], N);
    Ok(())
}

/// Add one mana of the kind `A`, then one of the kind `B` (CR 106.4): "Add {R}{G}", "Add {B}{R}" (`Mana::R as u8`, `Mana::G as u8`).
/// Burning-Tree Emissary and Flamecache Gecko print it.
pub fn add_one_each_of_two_kinds<const A: u8, const B: u8>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana(item.controller, Mana::ALL[A as usize], 1);
    g.add_mana(item.controller, Mana::ALL[B as usize], 1);
    Ok(())
}

/// Switch a creature's power and toughness until end of turn (CR 613.4d, 611.2a).
/// Transmutation and Twisted Image print this effect.
pub fn switch_power_toughness_this_turn(g: &mut dyn Game, source: ObjectId, creature: ObjectId) {
    g.add_effect(source, creature, EffectKind::SwitchPt, Duration::EndOfTurn);
}

/// "Switch the power and toughness of each of up to two target creatures until end of turn", or of any number of them (CR 613.4d,
/// 611.2a): each still a legal target as it resolves is switched, all of them in one instruction (`Game::one_instruction`), so the
/// state triggers judge it whole; one that has become illegal is skipped (CR 608.2b). Inversion Behemoth and Invert print it.
pub fn switch_power_toughness_of_each_target(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        for creature in crate::targets::legal_objects(g, item) {
            switch_power_toughness_this_turn(g, item.object, creature);
        }
        Ok(())
    })
}

/// Triskelion and Walking Ballista both remove a +1/+1 counter to deal one damage to any target (CR 602.2, 115.4).
pub const REMOVE_PLUS_ONE_TO_DEAL_ONE: AbilityDef = ability(
    remove_counters(CounterKind::PlusOne, 1),
    damage_first_target::<1>,
    "Remove a +1/+1 counter from this creature: It deals 1 damage to any target.",
).targets(&[crate::targets::ANY]);

/// "Permanents your opponents control lose hexproof and indestructible until end of turn" (CR 611.2c, 702.11, 702.12): the permanents
/// those opponents control as the ability resolves, and only those, so one that arrives later keeps both. Shadowspear and The Fire
/// Nation Drill print it.
pub fn opponents_permanents_lose_hexproof_and_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lost = Keywords::of(&[Keyword::Hexproof, Keyword::Indestructible]);
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let permanents: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| opponents.contains(&g.controller(id))).collect();
    instruction(g, |g| {
        for permanent in permanents {
            g.add_effect(item.object, permanent, EffectKind::LoseKeywords(lost), Duration::EndOfTurn);
        }
    });
    Ok(())
}

/// "You may pay [cost]. If you do, return this card from your graveyard to the battlefield [with counters on it]" (CR 118.12,
/// 603.4, 122.6): the payment is chosen as the ability resolves, and the card returns as a new object under its owner's control. Once the
/// card is no longer the object that triggered (CR 400.7) nothing is asked and nothing returns. The card is asked of its own
/// graveyard, so the ability functions only there (CR 113.6m). Forsaken Miner and Wolfbat print it.
pub fn may_pay_to_return_this_to_the_battlefield(
    g: &mut dyn Game,
    item: &StackItem,
    price: Cost,
    question: &'static Question,
    counters: &[(CounterKind, i32)],
) -> Result<(), Suspend> {
    if is_live(g, item.object) && g.may_pay(g.item_asker(item, item.controller), item.object, price, question)? {
        g.put_onto_battlefield_with_counters(item.object, item.controller, false, counters)?;
    }
    Ok(())
}

/// "You control target opponent during their next turn" (CR 724.1), the player being the ability's first target: its controller
/// makes every choice and decision that player would make during the next turn they actually take; nothing if the target is no
/// longer legal as it resolves (CR 608.2b). Construct a Cosmic Cube and The Dominion Bracelet print it, and Mindslaver of "target player".
pub fn control_target_player_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = crate::targets::player(g, item, 0) else { return Ok(()) };
    g.control_next(item, player, ControlWindow::Turn { then_extra_turn: false });
    Ok(())
}

/// "Draw a card for each artifact you control" (CR 121.2): the artifacts the ability's controller controls as it resolves
/// (CR 608.2h), drawn as one draw of that many. Memnarch, the Warden and Edgar, King of Figaro print it.
pub fn draw_a_card_for_each_artifact_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let count = crate::artifacts_you_control(g, item.controller) as u32;
    g.draw(item.controller, count);
    Ok(())
}

/// "Draw a card for each green creature you control" (CR 121.1, 608.2h): counted as the ability resolves, its own source among
/// them if that is a green creature still there; "green" is read through the words of its text (CR 612.2). Regal Force and
/// Freyalise, Llanowar's Fury print it.
pub fn draw_a_card_for_each_green_creature_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let green = g.words(item.object).color(Color::Green);
    let count = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).colors.has(green))
        .count();
    g.draw(item.controller, count as u32);
    Ok(())
}

/// "Draw a card for each tapped creature your opponents control" (CR 121.2): the tapped creatures the ability controller's
/// opponents control as it resolves, as the layers make them (CR 608.2h, 613), drawn as one draw of that many. Summon: Shiva's
/// chapter III and Hylda's Crown of Winter print it.
pub fn draw_a_card_for_each_tapped_creature_your_opponents_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().opponents(item.controller).collect();
    let tapped = g
        .state()
        .battlefield()
        .iter()
        .copied()
        .filter(|&id| opponents.contains(&g.controller(id)) && g.obj(id).tapped && g.chars(id).is(CardType::Creature))
        .count() as u32;
    draw(g, item, tapped)
}

/// "Attacking creatures get +`power`/+`toughness` until end of turn" (CR 611.2c): the creatures attacking as `source`'s spell
/// or ability resolves, whoever controls them, and none that attack or are put onto the battlefield attacking later. One
/// instruction. Army of Allah, Auron's Inspiration and Morale print it.
pub fn attacking_creatures_get(g: &mut dyn Game, source: ObjectId, power: i32, toughness: i32) {
    attacking_creatures_get_and_maybe_gain_trample(g, source, power, toughness, false);
}

/// "Attacking creatures get +`P`/+`T` until end of turn" as a spell's or ability's whole effect: `attacking_creatures_get` with
/// the numbers printed (CR 611.2c). Army of Allah, Auron's Inspiration and Trumpet Blast (+2/+0), Duergar Mine-Captain (+1/+0),
/// Morale, Pianna, Nomad Captain and Iroh, Firebending Instructor (+1/+1) print it.
pub fn attacking_creatures_get_until_end_of_turn<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attacking_creatures_get(g, item.object, P, T);
    Ok(())
}

/// "Other attacking creatures get +`P`/+`T` until end of turn" as an ability's whole effect (CR 611.2c): the creatures attacking
/// as it resolves but its source, whoever controls them, and none that attack or enter attacking later. Battle cry (+1/+0),
/// Honored Crop-Captain (+1/+0) and Jelenn Sphinx (+1/+1) print it.
pub fn other_attacking_creatures_get_until_end_of_turn<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = item.object;
    pump_creatures_where(g, source, |g, id| id != source && g.is_attacking(id), P, T);
    Ok(())
}

/// "It gets +1/+0 until end of turn for each other attacking [subtype]" (CR 608.2h, 611.2c): the other creatures with the subtype
/// attacking as the ability resolves, counted then. Aurochs and Aurochs Herd print it.
pub fn source_gets_plus_one_for_each_other_attacking_subtype(g: &mut dyn Game, item: &StackItem, subtype: Subtype) -> Result<(), Suspend> {
    let word = g.words(item.object).subtype(subtype);
    let count = g.state().attackers.iter().filter(|a| a.id != item.object && g.chars(a.id).has_subtype(word)).count() as i32;
    crate::pump(g, item.object, item.object, count, 0);
    Ok(())
}

/// "Attacking creatures [that `wanted`] gain [keywords] until end of turn" (CR 611.2c, 702): the creatures attacking as
/// `source`'s spell or ability resolves that `wanted` accepts, whoever controls them, in one instruction; none that attack or
/// come to qualify later. Iron Man, Armored Avenger's "other attacking modified creatures gain flying" prints it.
pub fn attacking_creatures_where_gain(g: &mut dyn Game, source: ObjectId, keywords: Keywords, wanted: impl Fn(&dyn Game, ObjectId) -> bool) {
    let attackers: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.is_attacking(id) && wanted(&*g, id)).collect();
    instruction(g, |g| {
        for id in attackers {
            g.add_effect(source, id, EffectKind::AddKeywords(keywords), Duration::EndOfTurn);
        }
    });
}

/// "Attacking creatures gain [keywords] until end of turn" as an ability's whole effect: `attacking_creatures_where_gain` for all
/// of them, `KEYWORDS` a `Keywords` as `u128` (`Keywords::of(&[Keyword::Trample]).0`). Chieftain en-Dal (first strike), Fangren
/// Pathcutter (trample) and Victory's Herald (flying and lifelink) print it.
pub fn attacking_creatures_gain_until_end_of_turn<const KEYWORDS: u128>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    attacking_creatures_where_gain(g, item.object, Keywords(KEYWORDS), |_, _| true);
    Ok(())
}

/// "Attacking creatures get +`power`/+`toughness` and gain trample until end of turn" (CR 611.2c): `attacking_creatures_get`
/// with trample given to the same creatures in the same instruction. Stampede and Provisions Merchant print it.
pub fn attacking_creatures_get_and_gain_trample(g: &mut dyn Game, source: ObjectId, power: i32, toughness: i32) {
    attacking_creatures_get_and_maybe_gain_trample(g, source, power, toughness, true);
}

fn attacking_creatures_get_and_maybe_gain_trample(g: &mut dyn Game, source: ObjectId, power: i32, toughness: i32, trample: bool) {
    let attackers: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.is_attacking(id)).collect();
    instruction(g, |g| {
        for id in attackers {
            crate::pump(g, source, id, power, toughness);
            if trample {
                gain_until_end_of_turn(g, source, id, Keyword::Trample);
            }
        }
    });
}

/// "Blocking creatures get +`power`/+`toughness` until end of turn" (CR 611.2c): the creatures blocking as `source`'s spell
/// or ability resolves, whoever controls them, and none that block later. One instruction. Piety and Rally print it.
pub fn blocking_creatures_get(g: &mut dyn Game, source: ObjectId, power: i32, toughness: i32) {
    let blockers: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.is_blocking(id)).collect();
    instruction(g, |g| {
        for id in blockers {
            crate::pump(g, source, id, power, toughness);
        }
    });
}

/// "Tap target [permanent]. It doesn't untap during its controller's untap step for as long as this [permanent] remains tapped"
/// (CR 701.26a, 611.2a, 502.3): taps the target if it is still legal (CR 608.2b), and that is a separate sentence from the
/// effect that holds it tapped (CR 608.2c). The card also sets `may_not_untap`. Ice Floe, Mole Worms and Phyrexian Gremlins
/// print it.
pub fn tap_target_it_doesnt_untap_while_this_remains_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(target) = crate::targets::object(g, item, 0) else { return Ok(()) };
    tap_targets(g, item)?;
    g.end_sentence();
    g.add_effect(item.object, target, EffectKind::DoesntUntap, Duration::WhileSourceTapped);
    Ok(())
}

/// "The next [creature] spell you cast this turn has [ability]" and "as you cast spells this turn, they gain [ability]" (CR 611.2f,
/// 611.2a): the first of the card's `lasting_spell_gains`, for `item`'s controller. Sloppity Bilepiper, Dark Apostle and Yidris,
/// Maelstrom Wielder print it with cascade; Smoldering Stagecoach makes two at once.
pub fn your_spells_gain_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.spells_gain_this_turn(item, 0);
    Ok(())
}

/// "Untap all creatures that attacked this turn" (CR 701.26b, 508.1, 400.7): Own the Day and World at War.
/// Current creatures, irrespective of controller; only the same object that was declared attacking counts.
/// All untap as one instruction, before any resulting triggers or state-based actions are processed.
pub fn untap_creatures_that_attacked_this_turn(g: &mut dyn Game) {
    let creatures: Vec<_> = g.state().battlefield().iter().copied()
        .filter(|&id| g.chars(id).is(CardType::Creature) && g.history().attacked_this_turn(id)).collect();
    g.untap_together(&creatures);
}

/// "Untap all attacking creatures. After this phase, there is an additional combat phase" (CR 701.26b, 508.1k, 500.8): every
/// creature attacking as this resolves, whoever controls it, untapped together; one removed from combat (CR 506.4) stays tapped.
/// The added phase follows this one directly, with no main phase between. Scourge of the Throne and Desert Were-Worm print it;
/// Hexplate Wallbreaker says "each attacking creature".
pub fn untap_attackers_and_add_a_combat_phase(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    untap_all_attacking_creatures(g);
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

/// "Untap all creatures you control. After this phase, there is an additional combat phase" (CR 701.26b, 500.8): the ability's
/// controller's creatures untapped together, then a combat phase directly after this one. Aurelia, the Warleader, Anzrag, the
/// Quake-Mole, Éomer, Marshal of Rohan, Port Razer, Breath of Fury and Savage Beating print it.
pub fn untap_your_creatures_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap_all_creatures_you_control(g, item)?;
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

/// "Untap it. After this phase, there is an additional combat phase" (CR 701.26b, 500.8), where "it" is the creature the
/// triggered ability is about. Genji Glove and Finest Hour print it.
pub fn untap_it_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.untap(creature);
    }
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

/// "Untap target creature. After this phase, there is an additional combat phase" (CR 701.26b, 500.8): every target still legal is
/// untapped. Raph & Leo, Sibling Rivals, Fear of Missing Out and the emblem of Zariel, Archduke of Avernus print it.
pub fn untap_targets_and_add_a_combat_phase(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    untap_targets(g, item)?;
    g.end_sentence();
    g.add_combat_phase();
    Ok(())
}

/// "After this main phase, there is an additional combat phase followed by an additional main phase" (CR 500.8): directly after
/// the main phase this resolves in. In any other phase there is no "this main phase" and nothing is added.
/// `untap_attackers_then_add_combat_and_main_phases` and Seize the Day use it.
pub fn add_combat_and_main_after_this_main_phase(g: &mut dyn Game) {
    if g.state().turn.step().is_main() {
        g.add_phases(PhaseAnchor::Current, &[PhaseSpec::Whole(Phase::Combat), PhaseSpec::Whole(Phase::Main)]);
    }
}

/// "Untap all attacking creatures" (CR 701.26b, 508.1k): every creature attacking as this is done, whoever controls it, untapped
/// together. Returns them, for a card that says what else they get ("They gain first strike": Karlach, Fury of Avernus);
/// `untap_attackers_and_add_a_combat_phase` is the same without that.
pub fn untap_all_attacking_creatures(g: &mut dyn Game) -> Vec<ObjectId> {
    let attacking: Vec<ObjectId> = g.state().attackers.iter().map(|a| a.id).collect();
    g.untap_together(&attacking);
    attacking
}

/// "Untap all other creatures you control" (CR 701.26b): Combat Celebrant and Ahn-Crop Champion.
/// The ability's controller chooses the set as it resolves; its source identity stays excluded even if
/// that object left, returned as a new object, or changed controllers (CR 113.7a, 400.7, 608.2h).
pub fn untap_other_creatures_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures: Vec<_> = g.permanents_of(item.controller).into_iter()
        .filter(|&id| id != item.object && g.chars(id).is(CardType::Creature)).collect();
    g.untap_together(&creatures);
    Ok(())
}

/// "Put N [kind] counters on this permanent" (CR 122.1a), where KIND is CounterKind::X as usize.
/// Armageddon Clock puts a doom counter and Time Bomb a time counter; Weather Maker puts a charge counter.
/// The engine handles a source that has left, placement replacements and counter restrictions.
pub fn counters_on_self<const KIND: usize, const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::ALL[KIND], N);
    Ok(())
}

/// "Put X [kind] counters on this permanent" (CR 122.1, 107.3a): the X announced for the ability, on its source, where KIND is
/// CounterKind::X as usize. Energy Vortex (vortex) and Helix Pinnacle (tower) print it; `x_plus_one_counters_on_this` is it with +1/+1
/// counters.
pub fn x_counters_on_self<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::ALL[KIND], item.x as i32);
    Ok(())
}

/// "Put X [kind] counters on this creature, where X is the exiled card's mana value" (CR 122.1, 608.2h, 202.3e) of an activated ability
/// whose cost's first part exiled the card, even if it has since left exile. KIND is CounterKind::X as usize. Necropolis prints it with
/// +0/+1 counters and Phyrexian Devourer with +1/+1 counters.
pub fn exiled_cards_mana_value_counters_on_self<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let value = crate::history::card_exiled_as_costs_mana_value(&*g, item, CostPart(0));
    g.add_counters(item.object, CounterKind::ALL[KIND], value as i32);
    Ok(())
}

/// "Put that many [kind] counters on this permanent" (CR 122.1), as many as the trigger counted (`data[0]`), where KIND is
/// CounterKind::X as usize. Simic Ascendancy and Font of Agonies print it.
pub fn that_many_counters_on_self<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_counters(item.object, CounterKind::ALL[KIND], item.data[0] as i32);
    Ok(())
}

/// "Put a [kind] counter on this permanent. Then if there are three or more [kind] counters on it, remove those counters,
/// transform it" (CR 122.1, 701.27): the counters are counted as the first sentence leaves them (CR 608.2c), so a
/// replacement that puts more counts too. The transform is the ability's own instruction about its source, which does
/// nothing if the permanent has transformed since the ability was activated (CR 701.27g). Whether there were three or more
/// is returned for what comes after (Hostile Hostel untaps it, Treasure Map creates three Treasures), which happens either way.
pub fn counter_then_transform_at_three<const KIND: usize>(g: &mut dyn Game, item: &StackItem) -> Result<bool, Suspend> {
    let kind = CounterKind::ALL[KIND];
    g.add_counters(item.object, kind, 1);
    g.end_sentence();
    let counters = g.obj(item.object).counters(kind);
    if counters < 3 {
        return Ok(false);
    }
    g.remove_counters(item.object, kind, counters);
    g.transform_by(item.object, item)?;
    Ok(true)
}

/// "You gain life equal to the sacrificed creature's toughness" (CR 608.2h, 119.3), as Diamond Valley and Life Chisel
/// print it. The first cost object is its original battlefield identity, so chars reads its last-known toughness.
/// The ability's controller gains the life; a nonpositive toughness does not make that player lose life (CR 107.1b).
pub fn gain_life_equal_sacrificed_creatures_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let amount = g.cost_objects(item).first().map_or(0, |&object| g.chars(object).toughness.unwrap_or(0)).max(0);
    g.gain_life(item.controller, amount);
    Ok(())
}

/// "Draw cards equal to the sacrificed creature's power, then discard DISCARD cards" (CR 121.1, 608.2c, 608.2h, 701.9): the power the
/// creature this activation's cost sacrificed (`Query::cost_objects`) had as it last existed on the battlefield, pumps and counters
/// included, whatever other activations are on the stack; a negative power draws none (CR 107.1b). The draws are done, then the
/// controller chooses DISCARD cards of their hand, the drawn ones included, and discards them together (all of a smaller hand), even
/// after drawing nothing. Tom, Bert, and William (one) and Greater Good (three) print it.
pub fn draw_sacrificed_creatures_power_then_discard<const DISCARD: u32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let power = g.cost_objects(item).first().and_then(|&creature| g.chars(creature).power).unwrap_or(0).max(0) as u32;
    player_draws_then_discards(g, item.controller, item.object, power, DISCARD)
}

/// "Put N charge counters on this artifact" (CR 122.1a): the source itself, as the ability resolves. Weather Maker prints it
/// with one, Starship Enterprise with four.
pub fn charge_counters_on_self<const N: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    counters_on_self::<{ CounterKind::Charge as usize }, N>(g, item)
}

/// "Draw that many cards" (CR 121.1, 608.2c): as many cards as the damage the trigger's event dealt to the player
/// (`StackItem::matched_damage_amount`). April, Reporter of the Weird prints it before a discard, Starship Enterprise alone, and Niv-Mizzet, Visionary for noncombat damage.
pub fn draw_that_many(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, item.matched_damage_amount());
    Ok(())
}

/// "Draw X cards, then you may put up to X land cards from your hand onto the battlefield tapped" (CR 121.1, 608.2c, 608.2d,
/// 614.1c): the draw is a sentence of its own, so the cards just drawn are in the hand to choose from (CR 603.3b), and the
/// "up to" is answered with any number from none to X. The lands are chosen together and put tapped (CR 101.4), and putting
/// one onto the battlefield is not playing it, so it uses no land play (CR 305.2). Lt. Arex, Ever-Adapting prints it with
/// three, Starfleet Communicator with X.
pub fn draw_then_may_put_up_to_lands_tapped(g: &mut dyn Game, player: PlayerId, source: ObjectId, most: u32) -> Result<(), Suspend> {
    g.draw(player, most);
    g.end_sentence();
    crate::hand::may_put_up_to_onto_battlefield_tapped(g, player, source, crate::select::land_cards(crate::select::up_to(most)))?;
    Ok(())
}

/// "Gain control of target creature for as long as this permanent remains on the battlefield" (CR 611.2b):
/// Infernal Denizen and The Akroan War. An effect whose duration never starts does nothing.
pub fn gain_control_of_target_while_source_on_battlefield(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::WhileSourceOnBattlefield);
    Ok(())
}

/// "Gain control of target creature for as long as this creature remains tapped" (CR 611.2b, 613.1b): Preacher and Callous
/// Oppressor. Nothing if the source has untapped or left the battlefield by then.
pub fn gain_control_of_target_while_source_tapped(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    g.gain_control(item.object, creature, item.controller, Duration::WhileSourceTapped);
    Ok(())
}

/// What the damage may take from any recipient, read before the damage is dealt: each player's life total and each
/// planeswalker's loyalty, since the damage may be redirected (CR 614.9) to one the spell never named, and may not take all of
/// it (CR 120.3b, 120.3c).
struct DrainedBefore {
    lives: Vec<i32>,
    loyalties: Vec<(ObjectId, i32)>,
}

impl DrainedBefore {
    fn read(g: &dyn Game) -> DrainedBefore {
        let lives = g.state().players.iter().map(|player| player.life).collect();
        let loyalties = g
            .state()
            .battlefield()
            .iter()
            .filter(|&&id| g.chars(id).types.has(CardType::Planeswalker))
            .map(|&id| (id, g.obj(id).counters(CounterKind::Loyalty)))
            .collect();
        DrainedBefore { lives, loyalties }
    }

    /// The most life the damage may gain, from `recipient`: a player's life total or a planeswalker's loyalty as they were
    /// before the damage, a creature's toughness as it is (not reduced by damage marked on it, Drain Life's ruling of
    /// 2004-10-04); a creature that is also a planeswalker is under both.
    fn cap(&self, g: &dyn Game, recipient: Target) -> i64 {
        let Target::Object(id) = recipient else {
            return recipient.player().map_or(0, |player| self.lives.get(player.0 as usize).map_or(0, |&life| i64::from(life)));
        };
        let mut cap = i64::MAX;
        if g.chars(id).types.has(CardType::Creature) {
            cap = cap.min(i64::from(g.chars(id).toughness.unwrap_or(0)));
        }
        if let Some(&(_, loyalty)) = self.loyalties.iter().find(|&&(walker, _)| walker == id) {
            cap = cap.min(i64::from(loyalty));
        }
        cap
    }
}

/// "[This] deals X damage to any target. You gain life equal to the damage dealt, but not more than the player's life total
/// before the damage was dealt, the planeswalker's loyalty before the damage was dealt, or the creature's toughness": `source`
/// deals `amount` damage to `target`, and this is the life it lets be gained, never below 0. The damage dealt is what the
/// damage events of this one instruction record after prevention and replacement (CR 120.3), so a prevented or reduced hit
/// gains less. A replacement may send the damage, or part of it, to another recipient (CR 614.9: Personal Incarnation's
/// "the next 1 damage ... is dealt to its owner instead", Harm's Way), and what reaches each is still damage dealt: each
/// recipient's share counts, up to that recipient's cap - the player, planeswalker or creature the text names is the one
/// dealt that damage. The caps are read before the damage, since it may remove life or loyalty (CR 120.3), a creature's
/// toughness as it is. Drain Life prints it; Soul Burn prints it under one more cap, the {B} spent on X.
pub fn deal_damage_for_drained_life(g: &mut dyn Game, source: ObjectId, target: Target, amount: u32) -> i64 {
    let before = DrainedBefore::read(g);
    let since = g.history().head() as usize;
    g.damage(source, target, amount);
    let mut dealt: Vec<(Target, i64)> = Vec::new();
    for record in &g.history().all()[since..] {
        if let Event::Damage { source: from, target: to, amount, .. } = record.event
            && from == source
        {
            match dealt.iter_mut().find(|(recipient, _)| *recipient == to) {
                Some((_, total)) => *total += i64::from(amount),
                None => dealt.push((to, i64::from(amount))),
            }
        }
    }
    dealt.into_iter().map(|(recipient, total)| total.min(before.cap(g, recipient).max(0))).sum()
}

/// "This creature gains shroud until end of turn and doesn't untap during your next untap step. Tap it" (CR 702.18a, 611.2a,
/// 502.3, 701.26a): three sentences in order (CR 608.2c), each about the ability's source, the second only while it is still the
/// same permanent (CR 400.7). Deep Spawn and Homarid Warrior print it.
pub fn this_gains_shroud_doesnt_untap_next_untap_step_then_taps(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_until_end_of_turn(g, item.object, item.object, Keyword::Shroud);
    g.end_sentence();
    if is_live(g, item.object) {
        g.add_effect(item.object, item.object, EffectKind::DoesntUntap, Duration::DuringNextUntapStepOf(item.controller));
    }
    g.end_sentence();
    g.tap_together(&[item.object]);
    Ok(())
}

/// "You may exile [that creature]. If you do, return it to the battlefield under its owner's control" (CR 701.13, 400.7, 111.7):
/// asked of the ability's controller only while the creature is still the permanent the ability meant (CR 400.7), and on a yes it
/// is exiled and comes back at once as a new object, a token not coming back at all. `exile_and_return` does the moving.
pub fn may_exile_then_return(g: &mut dyn Game, item: &StackItem, creature: ObjectId) -> Result<(), Suspend> {
    if !is_live(g, creature) || !g.is_on_battlefield(creature) {
        return Ok(());
    }
    if ask_may(g, item.controller, item.object, Purpose::Optional)? {
        crate::exile_and_return(g, &[creature])?;
    }
    Ok(())
}

/// "Unlock a locked door of [a Room]" (CR 709.5f): `player` chooses a locked half of the Room as the effect happens, named as the
/// halves are, which is no choice at all with one locked half; a Room that entered with neither half cast has both locked (CR
/// 709.5d). The chosen door is unlocked by `player`, so "when you unlock this door" sees them (CR 709.5h). Nothing if the Room has
/// no locked door left. Ghostly Dancers and Ghostly Keybearer print it.
pub fn unlock_a_locked_door(g: &mut dyn Game, player: PlayerId, source: ObjectId, room: ObjectId) -> Result<(), Suspend> {
    let locked = !g.obj(room).marks.doors & (DOOR_LEFT | DOOR_RIGHT);
    if let Some(door) = choose_a_door(g, player, source, room, locked)? {
        g.unlock_door(room, door, player);
    }
    Ok(())
}

/// "Target creature gets +P/+T and gains reach until end of turn. Untap it." (CR 611.2a, 701.26a, 608.2b): the spell's first target,
/// pumped and given reach for the rest of the turn as one sentence, then untapped; nothing for a target no longer legal as it resolves.
/// Tethermage's Advantage (+2/+2) and High Stride (+1/+3) print it.
pub fn first_target_gets_and_gains_reach_until_end_of_turn_then_untap<const P: i32, const T: i32>(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = crate::targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        crate::pump(g, item.object, creature, P, T);
        gain_until_end_of_turn(g, item.object, creature, Keyword::Reach);
    });
    g.untap(creature);
    Ok(())
}

/// "You may cast spells this turn as though they had flash" (CR 702.8a, 601.3, 514.2): until the turn's cleanup step, the resolving
/// spell's or ability's controller may cast any spell whenever they could cast an instant (CR 304.5) - from whatever zone something
/// lets them cast it, judged on the spell it would be (CR 601.3b); only spells, so abilities that may be activated only as a sorcery
/// stay so (the rulings), and what forbids a cast at such a time (Teferi, Time Raveler) still does (CR 101.2). A rule of the game
/// about the player, not an object's characteristic, so it reaches cards drawn after it begins and outlives the source (CR 611.2c).
/// "Spells" is every spell, here every card type (CR 205.2a): every spell has one, and a face-down spell is a
/// creature (CR 702.37c). This is how the fact is kept, decided once for every card that prints it: Borne Upon a Wind, Alchemist's
/// Refuge and Emergence Zone (an ability whose source was sacrificed to pay for it).
pub fn cast_spells_as_though_flash_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const SPELLS: TypeSet = TypeSet::of(&CardType::ALL);
    g.add_player_effect(item.controller, item.object, EffectKind::CastAsThoughFlash(SPELLS), Duration::EndOfTurn);
    Ok(())
}

/// "Lock or unlock a door of [a Room]" (CR 709.5f, 709.5g): `player` chooses either door, named as the halves are, and an unlocked
/// one is locked while a locked one is unlocked by `player` (so "when you unlock this door" sees them, CR 709.5h). Choosing the door
/// is the same as choosing to lock or to unlock and then a door of that kind, for the Room always has one door of each kind or two
/// of the same, and a kind with no door cannot be chosen. Nothing if the permanent is no Room. Marina Vendrell and Keys to the House
/// print it.
pub fn lock_or_unlock_a_door(g: &mut dyn Game, player: PlayerId, source: ObjectId, room: ObjectId) -> Result<(), Suspend> {
    let Some(door) = choose_a_door(g, player, source, room, DOOR_LEFT | DOOR_RIGHT)? else { return Ok(()) };
    if g.obj(room).marks.doors & door == 0 {
        g.unlock_door(room, door, player);
    } else {
        g.lock_door(room, door);
    }
    Ok(())
}

/// The door of `room` that `player` chooses from among the doors in `among` (CR 709.5f, 709.5g), each named as its half is; no
/// question with only one, and none at all when `among` is empty or the permanent is no Room (it has no halves to name).
fn choose_a_door(g: &mut dyn Game, player: PlayerId, source: ObjectId, room: ObjectId, among: u8) -> Result<Option<u8>, Suspend> {
    let Some((left, right)) = g.card(g.chars(room).card).split else { return Ok(None) };
    let doors: Vec<(u8, &'static CardDef)> = [(DOOR_LEFT, left), (DOOR_RIGHT, right)].into_iter().filter(|&(door, _)| among & door != 0).collect();
    Ok(match doors.as_slice() {
        [] => None,
        [(only, _)] => Some(*only),
        _ => {
            let labels = doors.iter().map(|&(_, half)| Label::Name(g.card_id(half))).collect();
            Some(doors[crate::choose::one_of(g, player, source, labels)? as usize].0)
        }
    })
}

/// "Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way."
/// Every hand goes at once (CR 701.9a, 101.4), nobody choosing; what each player discarded is the cards that left their
/// hand by it, wherever a replacement put them (madness, CR 702.35a); a card its owner can't be made to discard stays in
/// their hand and is not counted (CR 101.2: Tamiyo, Collector of Tales). Then each player draws that many, the active
/// player first (CR 121.2c). Windfall and Jace's Archivist print it.
pub fn each_player_discards_hand_then_draws_the_greatest(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let hands: Vec<ObjectId> = players.iter().flat_map(|&p| g.state().zone(Zone::hand(p)).to_vec()).collect();
    let discarded = g.discard_together(&hands);
    let greatest = players.iter().map(|&p| discarded.iter().filter(|&&card| g.obj(card).owner == p).count() as u32).max().unwrap_or_default();
    for &p in &players {
        g.draw(p, greatest);
    }
    Ok(())
}

/// "When this creature enters, exile a land you control" (Wormfang Turtle, Wormfang Newt; CR 607.2a, 608.2d): the controller
/// chooses one land they control as the ability resolves, and it is exiled with this creature, for its leaves ability to
/// return (`return_exiled_to_battlefield`). With no land to choose, nothing is exiled.
pub fn exile_a_land_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Land)).collect();
    let rule = crate::select::Selection::of(crate::select::exactly(1), &[crate::select::LAND]).called("land");
    let chosen = crate::choose::select(g, item.controller, item.object, Purpose::Exile, lands, rule)?;
    if !chosen.is_empty() {
        g.exile_with(&chosen, g.linked(item), false);
    }
    Ok(())
}

/// "It gains rebound" of the spell whose casting triggered the ability, its subject (CR 702.88a, 613.1f): the spell has rebound while
/// it is on the stack, so as it resolves it is exiled instead of put into its owner's graveyard and may be cast again at the
/// beginning of its controller's next upkeep. The trigger asks that it was cast from its controller's hand, rebound's own
/// condition. A spell already gone gains nothing (CR 400.7), and one that has rebound already has a redundant second instance
/// (CR 702.88c). Ojer Pakpatiq, Deepest Epoch and Narset Transcendent print it.
pub fn the_cast_spell_gains_rebound(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(spell) = item.subject.object() {
        g.add_effect(item.object, spell, EffectKind::AddKeywords(Keywords::of(&[Keyword::Rebound])), Duration::Indefinite);
    }
    Ok(())
}

/// "Each player's life total becomes the number of creatures they control." (CR 119.5): every count is taken as it resolves, and
/// each player gains or loses the difference, all in one event, so a player who can't gain life keeps a total below the count
/// (CR 119.7). A player with no creature goes to 0 and loses as a state-based action (CR 704.5a). Biorhythm and Shaman of
/// Forgotten Ways print it.
pub fn each_life_total_becomes_their_creature_count(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let changes: Vec<Together> = players
        .into_iter()
        .map(|player| Together::Life { player, amount: crate::creatures_you_control(g, player) as i32 - g.state().player(player).life })
        .collect();
    g.together(&changes);
    Ok(())
}

/// "Put any number of cards from your hand on the bottom of your library, then draw that many cards plus one." Any number is
/// chosen (none is an answer), their owner orders them when there is more than one (CR 401.4), they move together, and "that
/// many" is how many moved, a commander put into the command zone instead (CR 903.9b) among them (`moved_this_way`): one
/// instruction to draw that many plus one (CR 121.2a). Valakut Awakening and Into the Fire print it.
pub fn bottom_any_number_then_draw_that_many_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let who = item.controller;
    let hand = g.state().zone(Zone::hand(who)).to_vec();
    let mut bottomed = 0;
    if !hand.is_empty() {
        let cards = crate::choose::any_number_of(g, who, item.object, Purpose::PutOnBottom, "", hand.clone(), hand)?;
        let order = crate::library::ask_library_order(g, who, item.object, &cards, DestinationKind::LibraryBottom)?;
        let moved = moved_this_way(g, &order, |g| {
            g.put_into_library(&order, LibraryPlace::Bottom);
        });
        bottomed = moved.len() as u32;
    }
    g.draw(who, bottomed + 1);
    Ok(())
}
